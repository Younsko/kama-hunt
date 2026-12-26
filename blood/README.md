# 🩸 KamaHunt — Édition Blood (`v0.0.23`)

Implémentation native complète de **KamaHunt** (Chasse au Trésor + Chrono Kamas Net/h, tous serveurs **Dofus 3 Mono & Multi**) écrite en [**Blood**](https://blood-lang.org/) avec son moteur UI GPU natif (`pkg/ui` + `pkg/ui/app`).

## Ce que cette édition exploite dans Blood

- **Refinement types** ([clues.blood](clues.blood)) :
  - `MapAxis = i64 where self >= -200 && self <= 200`
  - `HuntDistance = i64 where self >= 1 && self <= 10`
- **Effets typés (`needs` / `provide`)** ([chrono.blood](chrono.blood)) :
  - `ChronoTracker` requiert `std.sys.Clock` → testé instantanément via `provide { std.sys.Clock.Test }`.
  - La persistance JSON requiert `std.sys.Fs` → testée 100% en RAM via `provide { std.sys.MemFs }`.
- **Overlay HUD natif** ([main.blood](main.blood)) :
  - Utilise directement `ui.app.WindowKind.OverlayHud { level: .Status }` de `pkg/ui`.
- **Zero third-party deps & `1.9 Mo` binaire natif** sur Linux x86-64.

## Compiler & Tester

Prérequis : [Blood `v0.0.23+`](https://github.com/anomalyco/blood) + Clang 16+.

```bash
cd blood
blood pkg fetch
blood check
blood test
blood build -o kama-hunt-blood
./kama-hunt-blood
```
