<div align="center">

<img src="assets/banner.svg" alt="DracoHunt — Native Rust Overlay for Dofus 3" width="100%" />

<br />
<br />

<p>
  <a href="https://github.com/Younsko/draco-hunt/actions/workflows/release.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Younsko/draco-hunt/release.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI%20%2F%20BUILD&color=3ACC8A" alt="CI Build" />
  </a>
  <a href="https://github.com/Younsko/draco-hunt/releases">
    <img src="https://img.shields.io/github/v/release/Younsko/draco-hunt?style=for-the-badge&logo=rust&logoColor=white&label=RELEASE&color=EEB944" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/RUST-100%25%20NATIVE-DEA584?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Native" />
  <img src="https://img.shields.io/badge/BINARY-5.6%20MB-1E2430?style=for-the-badge&labelColor=0D1017&color=5CA5FF" alt="5.6 MB Binary" />
  <img src="https://img.shields.io/badge/PLATFORM-WIN%20%7C%20LINUX%20%7C%20MACOS-1E2430?style=for-the-badge&labelColor=0D1017&color=94A3B8" alt="Cross-platform" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/LICENSE-MIT-3ACC8A?style=for-the-badge" alt="MIT License" />
  </a>
</p>

<p>
  <b>Overlay Rust ultra-léger, épinglable et sans Electron</b> pour enchaîner les <b>Chasses au Trésor</b> sur <b>Dofus 3 (Draconiros)</b> à vitesse maximale — avec <b>Chrono Kamas Net / Heure</b> intégré.
</p>

<p>
  <a href="#-aperçu">Aperçu</a> •
  <a href="#-pourquoi-rust-">Pourquoi Rust ?</a> •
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
> **Pas besoin d'installer Rust sur Windows !** Télécharge directement le binaire autonome **`draco-hunt-windows-x64.exe`** depuis la page [**Releases**](https://github.com/Younsko/draco-hunt/releases/latest) et double-clique dessus : il s'ancre automatiquement à droite par-dessus Dofus, sans fenêtre console.

---

## 📸 Aperçu

<div align="center">
  <img src="assets/preview.svg" alt="Aperçu DracoHunt — Chasse au Trésor & Chrono Kamas/h" width="100%" />
</div>

---

## ⚡ Pourquoi Rust ?

Les overlays classiques en Electron ou les onglets navigateur mangent 300+ Mo de RAM, imposent des `Alt+Tab` constants et rament à côté de Dofus 3 Unity. **DracoHunt** est compilé en natif avec `eframe`/`egui` (`opt-level = "z"`, LTO + strip) :

| Critère | **DracoHunt (Rust / egui)** | Onglet Navigateur | Overlay Electron |
| :--- | :---: | :---: | :---: |
| **Taille du binaire** | **`5.6 Mo`** | N/A | `140–220 Mo` |
| **RAM utilisée** | **`~25 Mo`** | `250–600 Mo` | `250–450 Mo` |
| **Démarrage à froid** | **`< 80 ms`** | `1–3 s` | `1.5–4 s` |
| **Recherche d'indice** | **`0 ms` (local en RAM)** | Latence réseau | Latence réseau |
| **Always-on-Top + Snap droite** | **✅ Natif 1-clic** | ❌ `Alt+Tab` | ⚠️ Lourd |
| **Auto-copie `/travel X,Y`** | **✅ Instantané** | ⚠️ Manuel | ⚠️ Variable |
| **Chrono Kamas Net/h intégré** | **✅ Inclus + Top activités** | ❌ | ❌ |
| **100% Passif (ToS Ankama)** | **✅ Zéro mémoire / paquets** | ✅ | ✅ |

---

## ✨ Fonctionnalités

<table>
<tr>
<td width="50%" valign="top">

### 🗺 Moteur Chasse au Trésor (`0 ms`)
- **Filtrage intelligent par direction** : affiche *uniquement* les indices réellement présents dans les **1 à 10 maps** devant toi, triés par distance.
- **Recherche floue & sans accents** : tape `epou` → `Épouvantail`, `pelle pl` → `Pelle plantée`, puis `Entrée`.
- **Auto-copie `/travel X,Y`** : valide l'indice → met à jour ta position et copie directement `/travel X,Y` dans ton presse-papiers (`Ctrl+V` + `Entrée` en jeu).
- **Mode Phorreur (`🐾`)** : grille `+1` à `+10` maps dans la direction choisie en 1 clic.
- **Coller coordonnées (`📋`)** : parse `[4, -12]`, `4,-12`, `/travel 4,-12` automatiquement.
- **Historique + `Ctrl+Z` + `+ Indice ici`** : corrige ou ajoute un indice localement si une map change après une MAJ.

</td>
<td width="50%" valign="top">

### 📌 Overlay Pensé pour le Monocompte
- **Fenêtre sans bordure (frameless)**, sombre et discrète par-dessus Dofus 3.
- **Épinglé (`📌`)** au premier plan par défaut, **ancré automatiquement à droite** au démarrage.
- **Snap 1-clic** : `⇥` droite, `⇤` gauche, ou glisser-déposer libre.
- **Mode compact (`▾`)** : replie l'overlay en micro-barre flottante `[X, Y] • /travel • Chrono K/h`.

### ⏱ Chrono Kamas Net / Heure
- **Lié aux chasses (`✓ Fin`)** : suit tes **chasses/h** et **kamas moyens / chasse**.
- **Gains rapides (`+25kk`, `+50kk`, `+100kk`, `1.2m`)** ou **Solde Début → Fin** + déduction des **coûts** (pain, clés, zaaps).
- **Classement persistant** : compare automatiquement tes activités les plus rentables sur **Draconiros**.

</td>
</tr>
</table>

---

## 🚀 Installation rapide

### Option 1 — Télécharger le binaire prêt à l'emploi (Recommandé)

1. Ouvre la page [**Releases**](https://github.com/Younsko/draco-hunt/releases/latest).
2. Télécharge **`draco-hunt-windows-x64.exe`** (Windows) ou **`draco-hunt-linux-x64`** (Linux).
3. Lance-le à côté de Dofus : au premier démarrage, il synchronise automatiquement la base d'indices communautaire (MIT) en cache local.

### Option 2 — Compiler depuis les sources (Windows / Linux / macOS)

Prérequis : [Rust (`rustup`)](https://rustup.rs/).

```bash
git clone https://github.com/Younsko/draco-hunt.git
cd draco-hunt
cargo build --release
```

Le binaire autonome optimisé est généré dans :
- **Windows** : `target\release\draco-hunt.exe`
- **Linux / macOS** : `target/release/draco-hunt`

Lancer les tests unitaires :

```bash
cargo test
```

---

## ⌨ Raccourcis clavier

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
    UI["Overlay Natif egui/eframe<br/>Frameless • Always-on-Top • 60 fps"]
    SOLVER["Moteur Local Rust<br/>Fuzzy FR • Scan 1..10 maps • 0 ms"]
    CHRONO["Chrono Kamas Net/h<br/>Sessions • Top Activités"]
    CLIP["Presse-papiers Natif<br/>Auto /travel X,Y"]
    CACHE[("Cache & Config Local<br/>clues_cache.json • sessions.json")]
    DBI["DBI API (MIT)<br/>Export indices + WorldGraph live"]

    UI <--> SOLVER
    UI <--> CHRONO
    UI --> CLIP
    SOLVER <--> CACHE
    CHRONO <--> CACHE
    UI -. "Sync async (thread dédié)" .-> DBI
    DBI -. "Cache local hors-ligne" .-> CACHE
```

<details>
<summary><b>📂 Structure du projet Rust</b></summary>

```text
draco-hunt/
├── assets/
│   ├── banner.svg          # Bannière hero vectorielle
│   └── preview.svg         # Aperçu dual-panel de l'overlay
├── src/
│   ├── main.rs             # Point d'entrée natif (sans console sur Windows)
│   ├── app.rs              # Interface overlay frameless, dock, raccourcis
│   ├── clues.rs            # Base d'indices FR, normalisation, fuzzy & solver 0 ms
│   ├── api.rs              # Worker HTTP async (ureq + rustls) vers DBI API (MIT)
│   ├── chrono.rs           # Chronomètre Kamas Net/h, parser kk/M & classement
│   └── storage.rs          # Persistance multi-OS (%APPDATA% / ~/.config)
├── .github/workflows/
│   └── release.yml         # CI + build auto Windows .exe & Linux + GitHub Releases
├── Cargo.toml
└── LICENSE                 # MIT
```

</details>

---

## 🛡 Sécurité & Règles Ankama

> [!IMPORTANT]
> **DracoHunt est 100% passif et respecte strictement les CGU Ankama :**
> - ❌ **Zéro** lecture mémoire du client Dofus
> - ❌ **Zéro** sniffing ou injection de paquets réseau
> - ❌ **Zéro** clic automatique, macro ou déplacement automatisé
> - ✅ Uniquement un assistant visuel externe + copie manuelle de `/travel X,Y` dans le presse-papiers

### Sources de données & Licence
- Données communautaires des indices : [**Dofus Batteries Included — DBI.Api**](https://github.com/Dofus-Batteries-Included/DBI.Api) (open-source, licence **MIT**).
- Code source de **DracoHunt** distribué sous licence [**MIT**](LICENSE).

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
        📍 <b>Paris, France</b> • Serveur <b>Draconiros (Monocompte)</b><br/>
        <i>Applied Agentic AI &amp; IT Operations • Python, Rust, MCP, n8n, PowerShell</i>
      </p>
      <p>
        <a href="https://github.com/Younsko">
          <img src="https://img.shields.io/badge/GitHub-Younsko-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub Younsko" />
        </a>
        <a href="https://github.com/Younsko/draco-hunt/releases">
          <img src="https://img.shields.io/badge/Download-.EXE%20Windows-EEB944?style=flat-square&logo=windows&logoColor=12141A" alt="Download Windows" />
        </a>
        <a href="https://github.com/Younsko/draco-hunt/issues">
          <img src="https://img.shields.io/badge/Feedback-Open%20Issue-3ACC8A?style=flat-square" alt="Open Issue" />
        </a>
      </p>
    </td>
  </tr>
</table>
</div>

<div align="center">
  <sub>Si <b>DracoHunt</b> te fait gagner des kamas sur Draconiros, lâche une ⭐ sur le repo !</sub>
</div>
