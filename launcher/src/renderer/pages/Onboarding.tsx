import React, { useState } from 'react';
import { Check, ArrowRight, LogIn, MessageCircle, ShieldCheck } from 'lucide-react';
import { call } from '../api';
import { useApp } from '../App';
import { Toggle } from '../ui';
import { LegalModal, LegalDoc } from './Settings';
import logo from '../logo.png';

/** First start: GDPR-compliant consent (nothing pre-ticked, optional features opt-in) and Microsoft login. */
export function Onboarding({ onDone }: { onDone: () => void }) {
	const { login, info } = useApp();
	const [step, setStep] = useState(0);
	const [terms, setTerms] = useState(false);
	const [privacy, setPrivacy] = useState(false);
	const [rpc, setRpc] = useState(false);
	const [doc, setDoc] = useState<LegalDoc | null>(null);

	const link = (d: LegalDoc, label: string) => <a href="#" onClick={e => { e.preventDefault(); e.stopPropagation(); setDoc(d); }}>{label}</a>;
	const check = (on: boolean, set: (v: boolean) => void, children: React.ReactNode) => (
		<div className={`check ${on ? 'on' : ''}`} onClick={() => set(!on)} role="checkbox" aria-checked={on}>
			<div className="box">{on ? <Check size={14} strokeWidth={3} /> : null}</div>
			<div className="t">{children}</div>
		</div>
	);

	return (
		<div className="onboard">
			<div className="onboard-card">
				<div className="steps"><i className="on" /><i className={step >= 1 ? 'on' : ''} /></div>
				{step === 0 ? (
					<>
						<img className="logo" src={logo} alt="" />
						<h1>Willkommen beim 3434 Launcher</h1>
						<p className="muted" style={{ margin: '0 0 22px' }}>Bevor es losgeht, bestätige bitte die Bedingungen. Der Launcher speichert alles nur auf deinem Computer – ohne Tracking.</p>
						{check(terms, setTerms, <><b>Ich akzeptiere die {link('terms-of-use', 'Nutzungsbedingungen')} und die {link('terms-of-service', 'Terms of Service')}.</b></>)}
						{check(privacy, setPrivacy, <><b>Ich habe die {link('privacy', 'Datenschutzerklärung')} gelesen.</b></>)}
						<div className="check" style={{ cursor: 'default', alignItems: 'center' }} onClick={() => info?.discordConfigured && setRpc(!rpc)}>
							<MessageCircle size={19} color="var(--text-2)" />
							<div className="t" style={{ flex: 1 }}>
								<b>Discord Rich Presence</b> <span className="faint">(optional)</span><br />
								Zeigt in Discord, was du spielst. Daten gehen dafür an Discord (USA). Jederzeit in den Einstellungen änderbar.
							</div>
							<Toggle on={rpc} disabled={!info?.discordConfigured} onChange={setRpc} />
						</div>
						<div className="row" style={{ marginTop: 20 }}>
							<span className="faint row" style={{ fontSize: 12, gap: 6 }}><ShieldCheck size={14} />DSGVO-konform · keine Telemetrie</span>
							<div style={{ flex: 1 }} />
							<button className="btn primary lg" disabled={!terms || !privacy} onClick={async () => { await call('consent:accept', { discordRpc: rpc }); setStep(1); }}>
								Weiter<ArrowRight size={17} />
							</button>
						</div>
					</>
				) : (
					<>
						<img className="logo" src={logo} alt="" />
						<h1>Mit Microsoft anmelden</h1>
						<p className="muted" style={{ margin: '0 0 22px' }}>Zum Spielen brauchst du ein Microsoft-Konto mit Minecraft: Java Edition. Die Anmeldung läuft direkt bei Microsoft; dein Passwort sieht der Launcher nie.</p>
						<button className="btn primary lg" style={{ width: '100%' }} onClick={async () => { await login(); onDone(); }}><LogIn size={18} />Mit Microsoft anmelden</button>
						<button className="btn ghost" style={{ width: '100%', marginTop: 8 }} onClick={onDone}>Später</button>
					</>
				)}
			</div>
			{doc ? <LegalModal doc={doc} onClose={() => setDoc(null)} /> : null}
		</div>
	);
}
