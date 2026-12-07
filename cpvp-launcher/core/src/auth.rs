//! Sign-in with a Microsoft account, the way Microsoft recommends for desktop apps (RFC 8252): the login page
//! opens in the user's own browser, the password never passes through the launcher, and the answer comes back
//! to a one-time server on this computer (127.0.0.1 / ::1 only), protected with PKCE and a random state.
//!
//! Microsoft token -> Xbox Live token -> XSTS token -> Minecraft token -> Minecraft profile.

use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Digest;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use zeroize::Zeroizing;

use crate::error::{coded, Error, Result};
use crate::now_secs;
use crate::progress::Cancel;

pub const AUTHORIZE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
pub const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
pub const SCOPE: &str = "XboxLive.signin offline_access";
const XBL_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

/// How long the browser login may take.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(10 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthStep {
    /// Waiting for the user in the browser.
    Browser,
    Microsoft,
    Xbox,
    Minecraft,
    Profile,
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn random_b64(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    getrandom::fill(&mut bytes).expect("system random number generator");
    b64url(&bytes)
}

/// PKCE (RFC 7636): a secret verifier and its SHA-256 challenge.
pub struct Pkce {
    pub verifier: Zeroizing<String>,
    pub challenge: String,
}

pub fn challenge_for(verifier: &str) -> String {
    b64url(&sha2::Sha256::digest(verifier.as_bytes()))
}

pub fn pkce() -> Pkce {
    let verifier = Zeroizing::new(random_b64(64));
    let challenge = challenge_for(&verifier);
    Pkce { verifier, challenge }
}

pub fn authorize_url(client_id: &str, redirect_uri: &str, challenge: &str, state: &str) -> String {
    let mut url = url::Url::parse(AUTHORIZE_URL).expect("valid url");
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_mode", "query")
        .append_pair("scope", SCOPE)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", state)
        .append_pair("prompt", "select_account");
    url.into()
}

/// The Minecraft profile of an account.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// UUID without dashes.
    pub id: String,
    pub name: String,
    pub skin_url: Option<String>,
}

/// Result of a sign-in or a refresh.
pub struct Session {
    pub refresh_token: Zeroizing<String>,
    pub mc_token: Zeroizing<String>,
    pub mc_expires_at: u64,
    pub profile: Profile,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct TokenError {
    error: String,
    #[serde(default)]
    error_description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XboxResponse {
    token: String,
    display_claims: DisplayClaims,
}

#[derive(Deserialize)]
struct DisplayClaims {
    xui: Vec<Xui>,
}

#[derive(Deserialize)]
struct Xui {
    uhs: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XboxError {
    #[serde(rename = "XErr", default)]
    xerr: u64,
}

#[derive(Deserialize)]
struct McLogin {
    access_token: String,
    expires_in: u64,
}

#[derive(Deserialize)]
struct McProfile {
    id: String,
    name: String,
    #[serde(default)]
    skins: Vec<McSkin>,
}

#[derive(Deserialize)]
struct McSkin {
    state: String,
    url: String,
}

/// What an Xbox error number means for the user.
pub fn xbox_error_code(xerr: u64) -> &'static str {
    match xerr {
        2148916227 => "auth.xbox_banned",
        2148916229 => "auth.xbox_parental",
        2148916233 => "auth.no_xbox_profile",
        2148916234 => "auth.xbox_terms",
        2148916235 => "auth.xbox_region",
        2148916236 | 2148916237 => "auth.xbox_age_check",
        2148916238 => "auth.xbox_child",
        _ => "auth.xbox",
    }
}

async fn token_request(http: &reqwest::Client, form: &[(&str, &str)]) -> Result<TokenResponse> {
    let response = http.post(TOKEN_URL).form(form).send().await?;
    if response.status().is_success() {
        return Ok(response.json().await?);
    }
    let status = response.status();
    let error: TokenError =
        response.json().await.unwrap_or(TokenError { error: status.to_string(), error_description: String::new() });
    let code = match error.error.as_str() {
        "invalid_grant" => "auth.relogin",
        "invalid_client" | "unauthorized_client" | "invalid_request" => "auth.client_id",
        "access_denied" => "auth.denied",
        _ => "auth.microsoft",
    };
    let detail = error.error_description.lines().next().unwrap_or("").to_owned();
    Err(coded(code, format!("Microsoft: {} {detail}", error.error)))
}

/// Microsoft access token -> Minecraft token and profile.
pub async fn minecraft_session(
    http: &reqwest::Client,
    msa_token: &str,
    on_step: &(dyn Fn(AuthStep) + Sync),
) -> Result<(Zeroizing<String>, u64, Profile)> {
    on_step(AuthStep::Xbox);
    let xbl: XboxResponse = {
        let body = json!({
            "Properties": {"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={msa_token}")},
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        });
        let response = http.post(XBL_URL).header("Accept", "application/json").json(&body).send().await?;
        if !response.status().is_success() {
            return Err(coded("auth.xbox", format!("Xbox Live answered {}", response.status())));
        }
        response.json().await?
    };
    let uhs =
        xbl.display_claims.xui.first().map(|x| x.uhs.clone()).ok_or_else(|| coded("auth.xbox", "no user hash"))?;
    let xsts: XboxResponse = {
        let body = json!({
            "Properties": {"SandboxId": "RETAIL", "UserTokens": [xbl.token]},
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        });
        let response = http.post(XSTS_URL).header("Accept", "application/json").json(&body).send().await?;
        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            let error: XboxError = response.json().await.unwrap_or(XboxError { xerr: 0 });
            return Err(coded(xbox_error_code(error.xerr), format!("Xbox error {}", error.xerr)));
        }
        if !response.status().is_success() {
            return Err(coded("auth.xbox", format!("XSTS answered {}", response.status())));
        }
        response.json().await?
    };

    on_step(AuthStep::Minecraft);
    let login = {
        let body = json!({ "identityToken": format!("XBL3.0 x={uhs};{}", xsts.token) });
        let response = http.post(MC_LOGIN_URL).json(&body).send().await?;
        match response.status().as_u16() {
            200 => response.json::<McLogin>().await?,
            403 => return Err(coded("auth.app_not_approved", "Minecraft does not accept this app registration yet")),
            429 => return Err(coded("auth.rate_limited", "too many sign-ins, wait a few minutes")),
            status => return Err(coded("auth.minecraft", format!("Minecraft services answered {status}"))),
        }
    };
    let mc_token = Zeroizing::new(login.access_token);

    on_step(AuthStep::Profile);
    let response = http.get(MC_PROFILE_URL).bearer_auth(mc_token.as_str()).send().await?;
    let profile = match response.status().as_u16() {
        200 => response.json::<McProfile>().await?,
        404 => return Err(coded("auth.no_minecraft", "this account does not own Minecraft: Java Edition")),
        status => return Err(coded("auth.minecraft", format!("profile request answered {status}"))),
    };
    let skin_url = profile.skins.iter().find(|s| s.state == "ACTIVE").map(|s| s.url.clone());
    let profile = Profile { id: profile.id.replace('-', ""), name: profile.name, skin_url };
    Ok((mc_token, now_secs() + login.expires_in, profile))
}

/// Interactive sign-in. `open_browser` must open the given URL in the user's browser.
pub async fn login(
    http: &reqwest::Client,
    client_id: &str,
    open_browser: &(dyn Fn(&str) -> Result<()> + Sync),
    on_step: &(dyn Fn(AuthStep) + Sync),
    cancel: &Cancel,
) -> Result<Session> {
    let v4 = TcpListener::bind(("127.0.0.1", 0)).await?;
    let port = v4.local_addr()?.port();
    // "localhost" may resolve to ::1 first: listen there too if this system has IPv6.
    let v6 = TcpListener::bind(("::1", port)).await.ok();
    let redirect_uri = format!("http://localhost:{port}");
    let pkce = pkce();
    let state = random_b64(24);

    open_browser(&authorize_url(client_id, &redirect_uri, &pkce.challenge, &state))?;
    on_step(AuthStep::Browser);
    let code = tokio::time::timeout(LOGIN_TIMEOUT, wait_for_code(&v4, v6.as_ref(), &state, cancel))
        .await
        .map_err(|_| coded("auth.timeout", "the sign-in was not finished in time"))??;
    drop(v6);
    drop(v4);

    on_step(AuthStep::Microsoft);
    let tokens = token_request(
        http,
        &[
            ("client_id", client_id),
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", &redirect_uri),
            ("code_verifier", pkce.verifier.as_str()),
            ("scope", SCOPE),
        ],
    )
    .await?;
    let refresh_token =
        Zeroizing::new(tokens.refresh_token.clone().ok_or_else(|| coded("auth.microsoft", "no refresh token"))?);
    let msa = Zeroizing::new(tokens.access_token);
    let (mc_token, mc_expires_at, profile) = minecraft_session(http, &msa, on_step).await?;
    Ok(Session { refresh_token, mc_token, mc_expires_at, profile })
}

/// A new Minecraft token from a stored refresh token (no browser).
pub async fn refresh(http: &reqwest::Client, client_id: &str, refresh_token: &str) -> Result<Session> {
    let tokens = token_request(
        http,
        &[
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", SCOPE),
        ],
    )
    .await?;
    let msa = Zeroizing::new(tokens.access_token);
    // Microsoft may rotate the refresh token.
    let refresh_token = Zeroizing::new(tokens.refresh_token.unwrap_or_else(|| refresh_token.to_owned()));
    let (mc_token, mc_expires_at, profile) = minecraft_session(http, &msa, &|_| {}).await?;
    Ok(Session { refresh_token, mc_token, mc_expires_at, profile })
}

/// Answers browser requests on the loopback server until the one with our code arrives.
async fn wait_for_code(
    v4: &TcpListener,
    v6: Option<&TcpListener>,
    state: &str,
    cancel: &Cancel,
) -> Result<Zeroizing<String>> {
    loop {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let accepted = tokio::select! {
            r = v4.accept() => r,
            r = async { match v6 { Some(l) => l.accept().await, None => std::future::pending().await } } => r,
            _ = tokio::time::sleep(Duration::from_millis(250)) => continue,
        };
        let Ok((stream, peer)) = accepted else { continue };
        if !peer.ip().is_loopback() {
            continue;
        }
        match handle_callback(stream, state).await {
            Ok(Some(code)) => return Ok(code),
            Ok(None) => continue,
            Err(e) if e.code().starts_with("auth.") => return Err(e),
            Err(_) => continue,
        }
    }
}

/// What a request to the loopback server carried.
#[derive(Debug, PartialEq)]
pub enum Callback {
    Code(String),
    Error(String, String),
    WrongState,
    Other,
}

/// Parses the request line of a browser request (`GET /?code=...&state=... HTTP/1.1`).
pub fn parse_callback(request: &str, state: &str) -> Callback {
    let Some(target) = request.lines().next().and_then(|line| {
        let mut parts = line.split_whitespace();
        (parts.next() == Some("GET")).then(|| parts.next()).flatten()
    }) else {
        return Callback::Other;
    };
    let Ok(url) = url::Url::parse(&format!("http://localhost{target}")) else { return Callback::Other };
    if url.path() != "/" {
        return Callback::Other;
    }
    let mut code = None;
    let mut got_state = None;
    let mut error = None;
    let mut description = String::new();
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "code" => code = Some(value.into_owned()),
            "state" => got_state = Some(value.into_owned()),
            "error" => error = Some(value.into_owned()),
            "error_description" => description = value.into_owned(),
            _ => {}
        }
    }
    if got_state.as_deref() != Some(state) {
        return if code.is_some() || error.is_some() { Callback::WrongState } else { Callback::Other };
    }
    match (code, error) {
        (_, Some(error)) => Callback::Error(error, description),
        (Some(code), None) => Callback::Code(code),
        _ => Callback::Other,
    }
}

async fn handle_callback(mut stream: TcpStream, state: &str) -> Result<Option<Zeroizing<String>>> {
    let mut buf = Zeroizing::new(vec![0u8; 8192]);
    let mut len = 0;
    let read = async {
        loop {
            let n = stream.read(&mut buf[len..]).await?;
            if n == 0 {
                break;
            }
            len += n;
            if buf[..len].windows(4).any(|w| w == b"\r\n\r\n") || len == buf.len() {
                break;
            }
        }
        Ok::<_, std::io::Error>(())
    };
    tokio::time::timeout(Duration::from_secs(5), read).await.map_err(|_| coded("net.timeout", "slow request"))??;
    let request = Zeroizing::new(String::from_utf8_lossy(&buf[..len]).into_owned());
    let (status, page, result) = match parse_callback(&request, state) {
        Callback::Code(code) => ("200 OK", page(true), Ok(Some(Zeroizing::new(code)))),
        Callback::Error(error, description) => {
            let code = if error == "access_denied" { "auth.denied" } else { "auth.microsoft" };
            ("200 OK", page(false), Err(coded(code, format!("Microsoft: {error} {description}"))))
        }
        Callback::WrongState => ("400 Bad Request", page(false), Ok(None)),
        Callback::Other => ("404 Not Found", String::new(), Ok(None)),
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
    result
}

/// The page the browser shows after signing in. Self-contained: no scripts, no external resources.
fn page(ok: bool) -> String {
    let (title, de, en, color) = if ok {
        (
            "Angemeldet",
            "Du bist angemeldet. Du kannst dieses Fenster schließen und zum CPVP Launcher zurückkehren.",
            "You are signed in. You can close this window and return to the CPVP Launcher.",
            "#a78bfa",
        )
    } else {
        (
            "Nicht angemeldet",
            "Die Anmeldung hat nicht geklappt. Schließe dieses Fenster und versuche es im CPVP Launcher erneut.",
            "Signing in did not work. Close this window and try again in the CPVP Launcher.",
            "#f87171",
        )
    };
    format!(
        r#"<!doctype html><html lang="de"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>CPVP Launcher – {title}</title>
<style>html,body{{height:100%;margin:0}}body{{display:grid;place-items:center;background:radial-gradient(1200px 600px at 20% 10%,#3b1d6e 0,transparent 60%),radial-gradient(900px 500px at 90% 90%,#0e4d64 0,transparent 55%),#09070f;color:#ece9f6;font:16px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif}}
.card{{max-width:440px;padding:36px 40px;border-radius:20px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);box-shadow:0 30px 80px rgba(0,0,0,.5);text-align:center}}
.gem{{width:56px;height:56px;margin:0 auto 18px;transform:rotate(45deg);border-radius:10px;background:linear-gradient(135deg,{color},#22d3ee);box-shadow:0 0 40px {color}}}
h1{{margin:0 0 10px;font-size:22px}}p{{margin:6px 0;color:#b9b4cc}}.en{{font-size:13px;color:#8c87a3}}</style></head>
<body><div class="card"><div class="gem"></div><h1>{title}</h1><p>{de}</p><p class="en">{en}</p></div></body></html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge() {
        // computed independently: base64url(sha256(verifier)) without padding
        assert_eq!(
            challenge_for("dBjftJeZ4CVP-mB92K1uhbgsVbF2bqF9dJp4qWrrVdA"),
            "RhyeOsUYhFcTMdMBwN0n_N2Z4ZTuSCOL71Hvij1K4ZY"
        );
        let p = pkce();
        assert!(p.verifier.len() >= 43 && p.verifier.len() <= 128);
        assert_eq!(p.challenge, challenge_for(&p.verifier));
        assert_ne!(pkce().verifier.as_str(), p.verifier.as_str());
    }

    #[test]
    fn authorize() {
        let url = url::Url::parse(&authorize_url("cid", "http://localhost:1234", "chal", "st")).unwrap();
        let pairs: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(url.host_str(), Some("login.microsoftonline.com"));
        assert_eq!(pairs["client_id"], "cid");
        assert_eq!(pairs["redirect_uri"], "http://localhost:1234");
        assert_eq!(pairs["scope"], "XboxLive.signin offline_access");
        assert_eq!(pairs["code_challenge_method"], "S256");
        assert_eq!(pairs["state"], "st");
    }

    #[test]
    fn callbacks() {
        assert_eq!(
            parse_callback("GET /?code=M.C1_abc&state=s1 HTTP/1.1\r\nHost: x\r\n\r\n", "s1"),
            Callback::Code("M.C1_abc".into())
        );
        assert_eq!(parse_callback("GET /?code=x&state=evil HTTP/1.1\r\n\r\n", "s1"), Callback::WrongState);
        assert_eq!(
            parse_callback(
                "GET /?error=access_denied&error_description=The+user+said+no&state=s1 HTTP/1.1\r\n\r\n",
                "s1"
            ),
            Callback::Error("access_denied".into(), "The user said no".into())
        );
        assert_eq!(parse_callback("GET /favicon.ico HTTP/1.1\r\n\r\n", "s1"), Callback::Other);
        assert_eq!(parse_callback("POST /?code=x&state=s1 HTTP/1.1\r\n\r\n", "s1"), Callback::Other);
    }

    #[test]
    fn xbox_errors() {
        assert_eq!(xbox_error_code(2148916233), "auth.no_xbox_profile");
        assert_eq!(xbox_error_code(2148916238), "auth.xbox_child");
        assert_eq!(xbox_error_code(1), "auth.xbox");
    }

    #[tokio::test]
    async fn loopback_server_answers_the_browser() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser = tokio::spawn(async move {
            // a stray request first, then the real redirect
            for path in ["/favicon.ico", "/?code=the-code&state=st"] {
                let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
                s.write_all(format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).await.unwrap();
                let mut out = String::new();
                s.read_to_string(&mut out).await.unwrap();
                if path.contains("code") {
                    assert!(out.starts_with("HTTP/1.1 200"));
                    assert!(out.contains("Du bist angemeldet"));
                    assert!(!out.contains("<script"));
                }
            }
        });
        let code = wait_for_code(&listener, None, "st", &Cancel::new()).await.unwrap();
        assert_eq!(code.as_str(), "the-code");
        browser.await.unwrap();
    }

    #[tokio::test]
    async fn login_can_be_cancelled() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let cancel = Cancel::new();
        cancel.cancel();
        assert!(matches!(wait_for_code(&listener, None, "st", &cancel).await, Err(Error::Cancelled)));
    }
}
