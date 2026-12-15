# Projektplan: Antivirus / Anti-Malware auf Niveau „Malwarebytes Premium“

Arbeitstitel: **Sentinel** (Platzhalter, frei änderbar)
Status: Planung – ein erster Prototyp (Engine, CLI, GUI) steht unter [`sentinel/`](../sentinel/README.md)
Stand: 15.12.2026

---

## 1. Ziel und Abgrenzung

**Ziel:** Ein Endpoint-Schutzprodukt für Windows (Phase 1) und macOS (Phase 2), das in Erkennung, Echtzeitschutz und Bereinigung mit Malwarebytes Premium vergleichbar ist.

**Funktionsumfang (Feature-Parität mit Malwarebytes Premium):**

| Bereich | Malwarebytes Premium | Sentinel-Ziel |
|---|---|---|
| On-Demand-Scan (Schnell / Voll / Benutzerdefiniert) | ✔ | ✔ |
| Echtzeitschutz Dateien | ✔ | ✔ |
| Verhaltensbasierte Erkennung (Exploit, Ransomware) | ✔ | ✔ |
| Web-Schutz (bösartige Domains/IPs, Phishing) | ✔ | ✔ |
| PUP/PUM-Erkennung (Adware, Toolbars, Registry-Manipulation) | ✔ | ✔ |
| Rootkit-Scan | ✔ | ✔ |
| Quarantäne + Wiederherstellung | ✔ | ✔ |
| Rollback nach Ransomware (Windows) | teilweise | ✔ (Phase 3) |
| Browser-Erweiterung (Ad/Tracker/Scam-Block) | ✔ | ✔ (Phase 3) |
| Zentrale Verwaltung / Lizenzierung | ✔ | ✔ |
| Koexistenz mit Defender bzw. Registrierung als primärer AV | ✔ | ✔ |

**Nicht im Umfang (v1):** Firewall-Ersatz, VPN, Passwort-Manager, EDR für Unternehmen, Linux-Client.

---

## 2. Gesamtarchitektur

```
┌──────────────────────────────────────────────────────────────┐
│                          Cloud-Backend                        │
│  Reputation-API · Signatur-CDN · Telemetrie · Sandbox-Farm    │
│  ML-Training · Lizenzserver · Update-Server · Admin-Portal    │
└───────────────▲───────────────────────────▲──────────────────┘
                │ TLS 1.3 + Cert-Pinning     │
┌───────────────┴───────────────────────────┴──────────────────┐
│                       Endpoint-Client                         │
│                                                               │
│  UI (unprivilegiert)  ◄──IPC (signiert)──►  Service (SYSTEM)  │
│                                              │                │
│      ┌───────────────────────────────────────┼─────────────┐  │
│      │ Scan-Engine │ Verhaltens-Engine │ Web-Schutz │ Remed.│  │
│      └───────────────────────────────────────┼─────────────┘  │
│                                              │                │
│  Kernel: Minifilter · Process/Thread/Image-Callbacks ·       │
│          Registry-Callbacks · WFP-Callout · ELAM-Treiber      │
└──────────────────────────────────────────────────────────────┘
```

### 2.1 Komponenten (Windows)

1. **Kernel-Treiber** (C, WDK)
   - **File-System-Minifilter**: Abfangen von Create/Write/Rename/Close für Echtzeit-Scan, Ransomware-Erkennung, Selbstschutz.
   - **Prozess-/Thread-/Image-Load-Callbacks** (`PsSetCreateProcessNotifyRoutineEx`, `PsSetLoadImageNotifyRoutine`): Prozess-Blockierung vor Start.
   - **Registry-Callbacks** (`CmRegisterCallbackEx`): Persistenz-Erkennung, Schutz eigener Schlüssel.
   - **Object-Callbacks** (`ObRegisterCallbacks`): Schutz eigener Prozesse vor Terminierung/Injection.
   - **WFP-Callout-Treiber**: Web-Schutz auf Netzwerkebene (Verbindungen zu bösartigen IPs/Domains blockieren).
   - **ELAM-Treiber** (Early Launch Anti-Malware): Start vor anderen Boot-Treibern, Voraussetzung für Protected Process Light (PPL).
2. **Schutz-Service** (C++ oder Rust, läuft als PPL-Antimalware-Dienst)
   - Orchestriert Engines, Policies, Updates, Quarantäne, Telemetrie.
3. **Scan-Engine** (Rust empfohlen – Speichersicherheit beim Parsen feindlicher Dateien)
4. **Verhaltens-Engine** (Regel- und ML-basiert, Event-Stream aus Kernel + ETW)
5. **Remediation-Engine** (Bereinigung, Quarantäne, Rollback)
6. **UI-Client** (z. B. WinUI 3 / .NET oder Tauri; unprivilegiert)
7. **Updater** (signierte Delta-Updates für Signaturen, Engine, Programm)
8. **Browser-Erweiterung** (Chrome/Edge/Firefox, Manifest V3)

### 2.2 Komponenten (macOS, Phase 2)

- **Endpoint Security Framework** (System Extension) statt Kernel-Treiber
- **Network Extension** (Content Filter / DNS Proxy) für Web-Schutz
- Notarisierung, Full-Disk-Access-Onboarding, Swift-UI
- Scan- und Verhaltens-Engine werden als plattformneutraler Rust-Kern wiederverwendet

---

## 3. Erkennungstechnologien (mehrschichtig)

Die Erkennungsrate von Malwarebytes beruht auf der **Kombination** mehrerer Schichten. Plan:

### Schicht 1 – Statische Erkennung
- **Hash-Signaturen** (SHA-256, plus Fuzzy-Hashes: ssdeep/TLSH für Varianten)
- **Muster-Signaturen** in eigener Regelsprache, YARA-kompatibel
- **Generische Signaturen** auf PE-Strukturmerkmale (Sections, Imports, Entropie, Packer)
- **Unpacker/Emulator**: Entpacken gängiger Packer (UPX, MPRESS, Themida-Erkennung), leichtgewichtiger x86/x64-Emulator für Laufzeit-Entpacker
- **Datei-Parser**: PE, ELF, Mach-O, Office (OLE/OOXML, VBA-Makros), PDF, LNK, Skripte (PS1, JS, VBS, HTA), Archive (ZIP, RAR, 7z, ISO, CAB, MSI)

### Schicht 2 – Machine Learning (statisch)
- Gradient-Boosting-Modell (z. B. LightGBM) auf ~2.000–3.000 PE-Features (EMBER-ähnlich)
- Lokal per ONNX Runtime, < 10 ms pro Datei
- Getrennte Modelle für PE, Skripte, Office-Makros
- Schwellenwerte je Modus (Normal / Aggressiv), strenge False-Positive-Kontrolle

### Schicht 3 – Cloud-Reputation
- Hash-Lookup gegen Cloud (bekannt gut / bekannt böse / unbekannt + Prävalenz)
- Unbekannte, seltene Dateien → optionaler Upload zur Sandbox (mit Zustimmung)
- Lokaler Cache, Offline-Fallback auf Schichten 1+2

### Schicht 4 – Verhaltenserkennung (dynamisch, auf dem Endpoint)
- **Ransomware-Schutz**: Erkennung von Massen-Umbenennung/-Verschlüsselung (Entropie-Sprung beim Schreiben, Canary-/Köderdateien, Shadow-Copy-Löschung via `vssadmin`/WMI)
- **Exploit-Schutz**: Überwachung typischer Angriffsflächen (Browser, Office, PDF-Reader, Java) – z. B. Office startet PowerShell, ungewöhnliche Child-Prozesse, Heap-Spray/ROP-Indikatoren, Stack-Pivot-Prüfung bei kritischen API-Aufrufen
- **Living-off-the-Land**: Regeln für Missbrauch von `powershell`, `mshta`, `rundll32`, `regsvr32`, `certutil`, `wmic`
- **Persistenz-Erkennung**: Autostart, Dienste, geplante Tasks, WMI-Subscriptions, IFEO
- **Credential-Theft**: Zugriffe auf LSASS, Browser-Passwortdatenbanken
- ETW-Quellen (Microsoft-Windows-Threat-Intelligence via PPL, Kernel-Process, PowerShell, AMSI)

### Schicht 5 – AMSI-Integration
- Registrierung als AMSI-Provider → Scan von PowerShell-, JScript-, VBA- und .NET-Inhalten nach Deobfuskation

### Schicht 6 – Web-Schutz
- Blocklisten für Domains/IPs/URLs (Malware, Phishing, Scam, PUP-Downloads)
- Durchsetzung über WFP (IP) und DNS-Interception; Browser-Erweiterung für URL-Ebene
- Stündliche Delta-Updates

### PUP/PUM
- Eigene Kategorie mit konfigurierbarer Aktion (Warnen / Quarantäne / Ignorieren)
- Erkennung von Bundler-Installern, Browser-Hijacking (Startseite, Suchmaschine, Policies), Registry-Manipulationen (PUM: deaktivierter Task-Manager etc.)

---

## 4. Bereinigung (Remediation) – Kernstärke von Malwarebytes

- **Vollständige Spurenverfolgung**: Zu jeder erkannten Datei werden Autostart-Einträge, Dienste, Tasks, Registry-Werte, Shortcuts und Browser-Einstellungen ermittelt und mitbereinigt
- **Boot-Time-Remediation**: Gesperrte Dateien werden beim nächsten Neustart (vor Malware-Start, via Treiber) entfernt
- **Rootkit-Scan**: Cross-View-Vergleich (API-Sicht vs. Rohzugriff auf NTFS/Registry-Hives), MBR/VBR-Prüfung
- **Quarantäne**: verschlüsselt (AES-256), Metadaten für vollständige Wiederherstellung inkl. Registry
- **Ransomware-Rollback**: Copy-on-Write-Backup überschriebener Dateien durch Minifilter (Cache 72 h, Größenlimit), automatische Wiederherstellung nach Erkennung

---

## 5. Selbstschutz & Härtung

- Dienst als **Protected Process Light (Antimalware)** – erfordert ELAM-Treiber und Microsoft-Signatur
- Schutz von Dateien, Registry-Schlüsseln, Prozessen und Treiber gegen Manipulation
- Signierte Updates (Ed25519), Rollback bei fehlgeschlagenem Update
- Engine-Parsing in **Sandbox-Prozess** mit niedrigen Rechten (AppContainer); Parser in Rust + Fuzzing (cargo-fuzz, libFuzzer) gegen Ausnutzung des AV selbst
- Tamper-Protection mit Passwort für Deinstallation (optional)
- Schutz gegen BYOVD-Angriffe (Erkennung verwundbarer Treiber, Microsoft-Blockliste)

---

## 6. Cloud-Backend

| Dienst | Aufgabe | Technologie-Vorschlag |
|---|---|---|
| Reputation-API | Hash/URL-Bewertung, < 50 ms | Go/Rust, Redis/ScyllaDB, global verteilt |
| Signatur-/Update-CDN | Delta-Updates, mehrfach täglich | Object Storage + CDN |
| Sample-Pipeline | Annahme, Dedupe, statische Analyse | Kafka, Worker-Pool |
| Sandbox-Farm | Dynamische Analyse unbekannter Samples | CAPE/Cuckoo-basiert, eigene VMs, Anti-Evasion |
| ML-Plattform | Training, Evaluation, Versionierung | Python, LightGBM, MLflow |
| Telemetrie | Erkennungen, FP-Meldungen, Gesundheit | ClickHouse |
| Lizenz/Konten | Abos, Geräteverwaltung | Postgres, Stripe o. ä. |
| Admin-/Analysten-Portal | Signaturpflege, FP-Freigaben, Whitelisting | Web-App |

**Threat-Intelligence-Quellen:** eigene Telemetrie, Honeypots, Spam-Traps, Feeds (z. B. abuse.ch, VirusTotal-Lizenz, MISP), Tausch mit anderen Herstellern (sobald Mitglied in der Branche).

---

## 7. Qualitätssicherung

- **False-Positive-Kontrolle** (wichtigste Messgröße neben Erkennung):
  - Clean-Set mit > 10 Mio. sauberen Dateien (Windows-Updates, populäre Software, Treiber)
  - Jede Signatur/jedes Modell läuft vor Release gegen das Clean-Set
  - Zertifikats-Whitelist bekannter Herausgeber
- **Erkennungstests**: tägliche Läufe gegen frische Malware-Sets; Ziel-Kennzahlen:
  - ≥ 99 % bei Prävalenz-Malware, ≥ 95 % bei Zero-Day-Sets (Real-World-Test)
  - < 5 FPs pro AV-Test-/AV-Comparatives-Durchlauf
- **Performance**: Overhead < 5 % bei Dateikopie/App-Start, Leerlauf-RAM < 150 MB, Schnellscan < 60 s
- **Stabilität**: Treiber-Tests mit Driver Verifier, HLK-Tests, Crash-Telemetrie; gestaffelte Rollouts (1 % → 10 % → 100 %) für Engine- und Signatur-Updates (Lehre aus CrowdStrike 2024: Inhaltsupdates für Kernel-Komponenten niemals ungetestet auf alle Geräte)
- **Externe Zertifizierung**: AV-TEST, AV-Comparatives, SE Labs, MRG Effitas

---

## 8. Rechtliches, Zertifizierung & Compliance

- **Microsoft Virus Initiative (MVI)**-Mitgliedschaft → Voraussetzung für ELAM/PPL und Registrierung im Windows-Sicherheitscenter (Voraussetzung u. a.: bestandene unabhängige Tests, Unternehmensnachweise)
- **EV-Code-Signing-Zertifikat** + Microsoft-Attestierungssignatur für Treiber
- **Apple Developer ID** + Endpoint-Security-Entitlement (Antrag bei Apple)
- **DSGVO**: Telemetrie minimieren, Sample-Upload nur opt-in, Auftragsverarbeitung, Rechenzentren in der EU, Datenschutzerklärung
- **Rechtssicherheit PUP-Einstufung**: dokumentierte, öffentliche Kriterien (Schutz vor Klagen durch Softwarehersteller)
- **EU Cyber Resilience Act**: Schwachstellenmanagement, SBOM, Meldepflichten
- Umgang mit Malware-Samples: interner Sicherheitsprozess, isolierte Labore

---

## 9. Team & Aufwand (realistische Einschätzung)

Ein Produkt auf Malwarebytes-Niveau ist **kein Ein-Personen-Projekt**. Grobe Mindestbesetzung:

| Rolle | Anzahl |
|---|---|
| Windows-Kernel-/Treiberentwickler | 2–3 |
| Engine-Entwickler (Parser, Emulator, Unpacker) | 3–4 |
| Malware-Analysten / Signatur-Researcher (24/7-Abdeckung) | 6–10 |
| ML-/Data-Engineers | 2–3 |
| Backend/Cloud/DevOps | 3–4 |
| Client/UI (Windows, macOS) | 2–3 |
| QA / Testautomatisierung | 2–3 |
| Security (Produkt-Härtung, Pentest) | 1–2 |
| Produkt, Support, Recht | 3+ |

**Größenordnung:** ~25–35 Personen, **18–30 Monate** bis zu einem Produkt, das in unabhängigen Tests konkurrenzfähig ist. Die Software ist dabei nur ein Teil – die eigentliche Erkennungsqualität entsteht durch kontinuierliche Threat-Research und Daten.

---

## 10. Roadmap

### Phase 0 – Grundlagen (Monat 0–3)
- Architektur-Entscheidungen, Repo-Struktur, CI/CD, Code-Signing-Infrastruktur
- Malware-Labor, Sample-Sammlung, Clean-Set aufbauen
- Prototyp Scan-Engine (Hash + YARA + PE-Parser), CLI-Scanner

### Phase 1 – MVP Windows (Monat 3–9)
- Minifilter-Echtzeitschutz, Prozess-Callbacks
- Scan-Engine mit Archiv-/Office-/Skript-Parsern, erste ML-Modelle
- Cloud-Reputation v1, Update-Server
- Quarantäne, Basis-Remediation (Autostart, Dienste, Tasks)
- UI: Dashboard, Scans, Quarantäne, Einstellungen
- PUP/PUM-Erkennung
- Interne Beta

### Phase 2 – Premium-Schutzschichten (Monat 9–15)
- Verhaltens-Engine: Ransomware-Schutz, Exploit-Schutz, LotL-Regeln
- AMSI-Provider, Web-Schutz (WFP + DNS)
- Rootkit-Scan, Boot-Time-Remediation
- ELAM + PPL, Selbstschutz, MVI-Antrag
- Sandbox-Farm, ML-Pipeline automatisiert
- Öffentliche Beta, erste unabhängige Tests

### Phase 3 – Marktreife & Ausbau (Monat 15–24)
- Ransomware-Rollback, Browser-Erweiterung
- macOS-Client (Endpoint Security, Network Extension)
- Lizenz-/Kontoverwaltung, Mehrgeräte-Portal
- Zertifizierungen (AV-TEST, AV-Comparatives), Launch v1.0

### Phase 4 – Danach
- Android-Client, Business-/EDR-Variante, Identitätsschutz

---

## 11. Technologie-Stack (Empfehlung)

| Bereich | Wahl | Begründung |
|---|---|---|
| Kernel-Treiber | C (WDK) | Pflicht für Windows-Kernel |
| Engine & Parser | Rust | Speichersicherheit bei feindlichem Input |
| Service | Rust oder C++ | Performance, Windows-API-Nähe |
| Regeln | YARA-X-kompatibel + eigene Verhaltensregel-DSL | Ökosystem, Analysten-Produktivität |
| ML-Inferenz | ONNX Runtime | plattformübergreifend, schnell |
| Windows-UI | WinUI 3 (.NET) oder Tauri | native Optik bzw. Codewiederverwendung |
| macOS | Swift + Rust-Kern | Systemvorgaben Apple |
| Backend | Go/Rust-Microservices, Kafka, ClickHouse, Postgres, Redis | Skalierung, Latenz |
| Infrastruktur | Kubernetes, Terraform, EU-Hosting | DSGVO |

---

## 12. Hauptrisiken

| Risiko | Gegenmaßnahme |
|---|---|
| Treiberfehler → Bluescreens bei Kunden | Driver Verifier, Fuzzing, gestaffelte Rollouts, Safe-Mode-Fallback |
| Hohe False-Positive-Rate | großes Clean-Set, Zertifikats-Whitelist, Cloud-Override in Minuten |
| Keine MVI-/PPL-Zulassung | frühzeitig Tests bestehen, Unternehmensvoraussetzungen erfüllen; bis dahin Betrieb neben Defender |
| AV selbst wird angegriffen | Rust-Parser, Sandboxing, Fuzzing, Bug-Bounty |
| Zu wenig Threat-Daten zum Start | Feed-Lizenzen, Honeypots, Kooperationen |
| Rechtsstreit wegen PUP-Einstufung | öffentliche, nachvollziehbare Kriterien, Einspruchsverfahren |
| Kosten/Personal | MVP-Fokus auf Windows, Open-Source-Bausteine (YARA-X, ClamAV-Parser nur bei Lizenzkompatibilität prüfen) |

---

## 13. Nächste konkrete Schritte (wenn es losgehen soll)

1. Entscheidung: Rust-Kern + C-Treiber bestätigen
2. Repo-Struktur anlegen (`driver/`, `engine/`, `service/`, `ui/`, `cloud/`, `rules/`, `tests/`)
3. CLI-Prototyp: rekursiver Datei-Scan mit SHA-256-Liste + YARA-X-Regeln + PE-Parser
4. Testlabor: isolierte Windows-VMs, Sample-Bezug (z. B. MalwareBazaar), Clean-Set
5. Minifilter-Prototyp (Datei-Create abfangen → User-Mode-Scan → Allow/Block)
