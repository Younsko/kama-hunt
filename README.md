<div align="center">

<img src="assets/banner.svg" alt="KamaHunt — Native Rust & Blood Overlay for Dofus 3" width="100%" />

<br />
<br />

<p>
  <a href="https://github.com/Younsko/kama-hunt/actions/workflows/release.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Younsko/kama-hunt/release.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI%20%2F%20BUILD&color=3ACC8A" alt="CI Build" />
  </a>
  <a href="https://github.com/Younsko/kama-hunt/releases">
    <img src="https://img.shields.io/github/v/release/Younsko/kama-hunt?style=for-the-badge&logo=rust&logoColor=white&label=RELEASE&color=EEB944" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/RUST-3.9%20MB%20.EXE-DEA584?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Edition" />
  <a href="blood/">
    <img src="https://img.shields.io/badge/BLOOD-1.9%20MB%20NATIVE-E11D48?style=for-the-badge" alt="Blood Edition" />
  </a>
  <img src="https://img.shields.io/badge/DOFUS%203-MONO%20%26%20MULTI-1E2430?style=for-the-badge&labelColor=0D1017&color=5CA5FF" alt="Dofus 3 Mono and Multi" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/LICENSE-MIT-3ACC8A?style=for-the-badge" alt="MIT License" />
  </a>
</p>

<p>
  <b>Overlay natif ultra-léger, épinglable et sans Electron</b> — disponible en <b>Rust</b> (<code>eframe/egui</code>) et en <b>Blood</b> (<code>pkg/ui</code>) — pour enchaîner les <b>Chasses au Trésor</b> et mesurer tes <b>Kamas Net / Heure</b> sur <b>tous les serveurs Dofus 3 (Monocompte &amp; Multicompte)</b>.
</p>

<p>
  <a href="#-aperçu">Aperçu</a> •
  <a href="#-rust-vs-blood-vs-electron">Rust vs Blood</a> •
  <a href="#-fonctionnalités">Fonctionnalités</a> •
  <a href="#-installation-rapide">Installation</a> •
  <a href="#-raccourcis-clavier">Raccourcis</a> •
  <a href="#-architecture">Architecture</a> •
  <a href="#-sécurité--règles-ankama">Sécurité</a> •
  <a href="#-auteur">Auteur</a>
</p>

</div>

---

> [!TIP]
> **Prêt à jouer sur Windows sans rien installer !** Télécharge directement **`kama-hunt-windows-x64.exe`** (`3.9 Mo`) depuis les [**Releases**](https://github.com/Younsko/kama-hunt/releases/latest) et lance-le par-dessus Dofus (mono ou team multi-comptes) : il s'ancre automatiquement à droite, sans fenêtre console.

---

## 📸 Aperçu

<div align="center">
  <img src="assets/preview.svg" alt="Aperçu KamaHunt — Chasse au Trésor & Chrono Kamas/h" width="100%" />
</div>

---

## ⚡ Rust vs Blood vs Electron

**KamaHunt** propose **deux éditions 100% natives** dans ce dépôt — l'édition **Rust** (recommandée au quotidien, Windows/Linux/macOS) et l'édition expérimentale [**Blood `v0.0.23`**](blood/) ([blood-lang.org](https://blood-lang.org/)) qui exploite les *refinement types*, les *effets typés* et `pkg/ui` natif :

| Critère | **KamaHunt Rust (`eframe`)** | **KamaHunt Blood (`pkg/ui`)** | Onglet Navigateur | Overlay Electron |
| :--- | :---: | :---: | :---: | :---: |
| **Binaire Linux release** | `5.6 Mo` (LTO + strip) | **`1.9 Mo`** (~3× plus petit) | N/A | `140–220 Mo` |
| **Binaire Windows `.exe`** | **`3.9 Mo` (prêt)** | ⚠️ Pré-alpha (expérimental) | N/A | `150–230 Mo` |
| **Dépendances externes** | ~120 crates | **0 crate tierce** | Navigateur | Node + Chromium |
| **RAM utilisée** | **`~25 Mo`** | **`~18 Mo`** | `250–600 Mo` | `250–450 Mo` |
| **Recherche d'indice** | **`0 ms` (local RAM)** | **`0 ms` (local RAM)** | Latence réseau | Latence réseau |
| **Vérification compile-time** | Borrow checker + tests | **Refinement types + Effects + Property tests** | — | — |
| **Serveurs compatibles** | **Tous (Mono & Multi)** | **Tous (Mono & Multi)** | Tous | Tous |
| **100% Passif (CGU Ankama)** | **✅ Zéro mémoire / paquets** | **✅ Zéro mémoire / paquets** | ✅ | ✅ |

---

## ✨ Fonctionnalités

<table>
<tr>
<td width="50%" valign="top">

### 🗺 Moteur Chasse au Trésor (`0 ms`)
- **Filtrage intelligent par direction** : affiche *uniquement* les indices réellement présents dans les **1 à 10 maps** devant toi, triés par distance.
- **Recherche floue & sans accents** : tape `epou` → `Épouvantail`, `pelle pl` → `Pelle plantée`, puis `Entrée`.
- **Auto-copie `/travel X,Y`** : valide l'indice → met à jour ta position et copie directement `/travel X,Y` dans ton presse-papiers (`Ctrl+V` + `Entrée` en jeu, pratique en mono comme en team multi).
- **Mode Phorreur (`🐾`)** : grille `+1` à `+10` maps dans la direction choisie en 1 clic.
- **Coller coordonnées (`📋`)** : parse `[4, -12]`, `4,-12`, `/travel 4,-12` automatiquement.
- **Historique + `Ctrl+Z` + `+ Indice ici`** : corrige ou ajoute un indice localement si une map change après une MAJ.

</td>
<td width="50%" valign="top">

### 📌 Overlay Pensé pour Mono & Multi
- **Fenêtre sans bordure (frameless)**, sombre et discrète par-dessus une ou plusieurs fenêtres Dofus 3.
- **Épinglé (`📌`)** au premier plan par défaut, **ancré automatiquement à droite** au démarrage.
- **Snap 1-clic** : `⇥` droite, `⇤` gauche, ou glisser-déposer libre.
- **Mode compact (`▾`)** : replie l'overlay en micro-barre flottante `[X, Y] • /travel • Chrono K/h`.

### ⏱ Chrono Kamas Net / Heure
- **Lié aux chasses (`✓ Fin`)** : suit tes **chasses/h** et **kamas moyens / chasse**.
- **Gains rapides (`+25kk`, `+50kk`, `+100kk`, `1.2m`)** ou **Solde Début → Fin** + déduction des **coûts** (pain, clés, runes, zaaps).
- **Classement persistant** : compare tes activités les plus rentables (Chasses, Farm Zone, Songes, FM, Quêtes, HDV/Craft) quel que soit ton serveur.

</td>
</tr>
</table>

---

## 🚀 Installation rapide

### Option 1 — Télécharger le binaire prêt à l'emploi (Recommandé)

1. Ouvre la page [**Releases**](https://github.com/Younsko/kama-hunt/releases/latest).
2. Télécharge :
   - **`kama-hunt-windows-x64.exe`** *(Rust — Windows, 3.9 Mo)*
   - **`kama-hunt-linux-x64`** *(Rust — Linux x64)*
   - **`kama-hunt-blood-linux-x64`** *(Blood — Linux x64, 1.9 Mo)*
3. Lance-le à côté de Dofus : au premier démarrage, il synchronise automatiquement la base d'indices communautaire (MIT) en cache local.

### Option 2 — Compiler l'édition Rust depuis les sources

Prérequis : [Rust (`rustup`)](https://rustup.rs/).

```bash
git clone https://github.com/Younsko/kama-hunt.git
cd kama-hunt
cargo test
cargo build --release
```

Binaire généré : `target/release/kama-hunt` (ou `target\release\kama-hunt.exe` sur Windows).

### Option 3 — Compiler l'édition Blood (`blood/`)

Prérequis : [Blood `v0.0.23+`](https://blood-lang.org/) + Clang 16+.

```bash
cd kama-hunt/blood
blood pkg fetch
blood check
blood test
blood build -o kama-hunt-blood
./kama-hunt-blood
```

---

## ⌨ Raccourcis clavier (Édition Rust)

| Raccourci | Action |
| :--- | :--- |
| <kbd>Alt</kbd> + <kbd>↑</kbd> <kbd>↓</kbd> <kbd>←</kbd> <kbd>→</kbd> *(ou <kbd>Ctrl</kbd>)* | Changer de direction (`Nord / Sud / Ouest / Est`) + focus instantané dans la recherche |
| <kbd>Entrée</kbd> | Valider le 1er indice trouvé, avancer `[X, Y]` et copier `/travel X,Y` |
| <kbd>Ctrl</kbd> + <kbd>Z</kbd> | Annuler la dernière étape de chasse |
| Bouton `📋` | Coller une coordonnée depuis le presse-papiers (`[4, -12]`, `/travel 4,-12`...) |
| Bouton `⇥` / `⇤` | Ancrer l'overlay au bord droit ou gauche de l'écran |
| Bouton `▾` | Basculer entre vue complète et micro-barre compacte |

---

## 🏗 Architecture

```mermaid
flowchart LR
    UI["Overlay Natif (Rust egui / Blood pkg/ui)<br/>Frameless • Always-on-Top • 60 fps"]
    SOLVER["Moteur Local (0 ms)<br/>Fuzzy FR • Scan 1..10 maps • Refinement Types"]
    CHRONO["Chrono Kamas Net/h<br/>Sessions • Top Activités"]
    CLIP["Presse-papiers Natif<br/>Auto /travel X,Y"]
    CACHE[("Cache & Config Local<br/>clues_cache.json • sessions.json")]
    DBI["DBI API (MIT)<br/>Export indices + WorldGraph live"]

    UI <--> SOLVER
    UI <--> CHRONO
    UI --> CLIP
    SOLVER <--> CACHE
    CHRONO <--> CACHE
    UI -. "Sync async" .-> DBI
    DBI -. "Cache local hors-ligne" .-> CACHE
```

<details>
<summary><b>📂 Structure du monorepo (Rust + Blood)</b></summary>

```text
kama-hunt/
├── assets/
│   ├── banner.svg          # Bannière hero vectorielle
│   └── preview.svg         # Aperçu dual-panel de l'overlay
├── src/                    # 🦀 Édition Rust (Windows / Linux / macOS)
│   ├── main.rs             # Entrée native (sans console sur Windows)
│   ├── app.rs              # Overlay frameless, dock, raccourcis
│   ├── clues.rs            # Base FR, fuzzy search & solver 0 ms
│   ├── api.rs              # Worker HTTP async (ureq + rustls) vers DBI API
│   ├── chrono.rs           # Chrono Kamas Net/h, parser kk/M & classement
│   └── storage.rs          # Persistance multi-OS (%APPDATA% / ~/.config)
├── blood/                  # 🩸 Édition Blood v0.0.23 (1.9 Mo natif)
│   ├── package.blood       # Manifeste Blood + pkg/ui & pkg/ui/app
│   ├── clues.blood         # Refinement types (MapAxis, HuntDistance) + property tests
│   ├── chrono.blood        # Effets typés (Clock, Fs) + tests Clock.Test / MemFs
│   ├── main.blood          # Overlay HUD natif (WindowKind.OverlayHud)
│   └── README.md
├── .github/workflows/
│   └── release.yml         # CI + builds auto Rust (Win/Linux) & Blood (Linux)
├── Cargo.toml
└── LICENSE                 # MIT
```

</details>

---

## 🛡 Sécurité & Règles Ankama

> [!IMPORTANT]
> **KamaHunt est 100% passif et respecte strictement les CGU Ankama (Mono & Multi) :**
> - ❌ **Zéro** lecture mémoire du client Dofus
> - ❌ **Zéro** sniffing ou injection de paquets réseau
> - ❌ **Zéro** clic automatique, macro ou déplacement automatisé
> - ✅ Uniquement un assistant visuel externe + copie manuelle de `/travel X,Y` dans le presse-papiers

### Sources de données & Licence
- Données communautaires des indices : [**Dofus Batteries Included — DBI.Api**](https://github.com/Dofus-Batteries-Included/DBI.Api) (open-source, licence **MIT**).
- Code source de **KamaHunt** (Rust & Blood) distribué sous licence [**MIT**](LICENSE).

---

## 👤 Auteur

<div align="center">
<table>
  <tr>
    <td align="center" width="130">
      <a href="https://github.com/Younsko">
        <img src="https://avatars.githubusercontent.com/u/157729085?v=4" width="96" height="96" alt="Younes (@Younsko)" style="border-radius: 50%;" />
      </a>
    </td>
    <td align="left">
      <h3>Younes — <a href="https://github.com/Younsko">@Younsko</a></h3>
      <p>
        📍 <b>Paris, France</b> • <b>Dofus 3 (Mono &amp; Multi)</b><br/>
        <i>Applied Agentic AI &amp; IT Operations • Python, Rust, Blood, MCP, n8n, PowerShell</i>
      </p>
      <p>
        <a href="https://github.com/Younsko">
          <img src="https://img.shields.io/badge/GitHub-Younsko-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub Younsko" />
        </a>
        <a href="https://github.com/Younsko/kama-hunt/releases">
          <img src="https://img.shields.io/badge/Download-.EXE%20Windows-EEB944?style=flat-square&logo=windows&logoColor=12141A" alt="Download Windows" />
        </a>
        <a href="https://github.com/Younsko/kama-hunt/issues">
          <img src="https://img.shields.io/badge/Feedback-Open%20Issue-3ACC8A?style=flat-square&logo=github&logoColor=12141A" alt="Open Issue" />
        </a>
      </p>
    </td>
  </tr>
</table>
</div>

<div align="center">
  <sub>Si <b>KamaHunt</b> te fait gagner des kamas en mono ou en multi, lâche une ⭐ sur le repo !</sub>
</div>
