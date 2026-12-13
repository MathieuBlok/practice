# Practice

Oefenplatform met modules in categorieen (`web/categories.json`).

- `web/` : website (GitHub Pages) met de hub en de web-modules
- `web/modules/registry.json` : lijst met alle modules; elke module heeft een `module.json`
- `web/modules/brain/memory-trainer/` : Memory Trainer (rangen en baretemblemen)
- `aim/` modules (Grid, Twitch): komen in de Windows-app (Rust), nu alleen als beschrijving

Lokaal draaien: `cd web` en `python -m http.server`, daarna http://localhost:8000

Nieuwe module: map in `web/modules/<categorie>/<naam>/` met een `module.json`, en een regel in `registry.json`.
