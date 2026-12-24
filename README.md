# serverAssets

Serveur HTTP Rust léger (Axum 0.8 + Tokio) générant à la volée les SVG animés du navire pirate pour Authentik, synchronisés avec les éphémérides solaires et lunaires de Paris (`48.8566° N, 2.3522° E`). Distribué sous forme d'image conteneur statique (`distroless/static:nonroot`, multi-arch `amd64`/`arm64`).

## Routes

- `GET /healthz` — sonde Kubernetes (`200 OK`, `ok`)
- `GET /pirate-assets/pirate-scene.svg` (alias `/pirate-scene.svg`) — scène panoramique `1920x1080` animée (CSS + SMIL)
- `GET /pirate-assets/pirate-icon.svg` (alias `/pirate-icon.svg`) — icône/favicon renard pirate `512x512` (fond transparent)
- Toute autre route — `404 Not Found`

Les réponses SVG incluent `Cache-Control: no-store, no-cache, must-revalidate, max-age=0` et `Pragma: no-cache`.

### Paramètres de requête

| Paramètre | Défaut | Description |
| --- | --- | --- |
| `datetime` | maintenant (UTC) | Horodatage ISO-8601 (ex. `2026-12-24T01:28:00Z`) |
| `ship_x` | `SHIP_X` / `960` | Position horizontale du navire dans `pirate-scene.svg` |
| `moon_phase` | éphéméride réelle | Forçage de la phase lunaire dans `[0.0, 1.0)` (`0` Nouvelle, `0.25` 1er quartier, `0.5` Pleine, `0.75` Dernier quartier) |
| `bow_offset_x` | `-60` (HTTP) / `0` (CLI) | Décalage horizontal de la vague d'étrave (en pixels locaux du navire) |

## Options & variables d'environnement

| Option CLI | Variable | Défaut | Description |
| --- | --- | --- | --- |
| `--serve` | — | actif | Mode serveur HTTP (option conservée pour compatibilité) |
| `--host` | `HOST` | `0.0.0.0` | Adresse d'écoute HTTP |
| `--port` | `PORT` | `8080` | Port d'écoute HTTP |
| `--ship-x` | `SHIP_X` | `960` | Position horizontale par défaut du navire |
| `--bow-offset-x` | `BOW_OFFSET_X` | `-60` (HTTP) / `0` (CLI) | Décalage horizontal par défaut de la vague d'étrave |
| `--generate` | — | — | Génère les fichiers SVG sur disque puis quitte (activé aussi par `--out-dir` ou `--mode`) |
| `--out-dir` | — | `./generated` | Dossier de sortie en mode génération |
| `--mode` | — | `all` | Asset(s) à générer (`all`, `icon`, `scene`) |
| `--datetime` | — | maintenant (UTC) | Horodatage ISO-8601 en mode génération |
| `--moon-phase` | — | éphéméride réelle | Forçage de la phase lunaire en mode génération |
| `--icon-name` | — | `pirate-icon.svg` | Nom du fichier icône généré |
| `--scene-name` | — | `pirate-scene.svg` | Nom du fichier scène généré |

## Utilisation locale

```bash
# Tests & serveur HTTP local
cargo test
cargo run -- --port 8080

# Génération de fichiers SVG
cargo run --release -- --generate --out-dir ./generated --datetime 2026-12-17T22:45:00Z --ship-x 1180

# Image Docker
docker build -t serverassets:local .
docker run --rm -p 8080:8080 -e SHIP_X=1180 serverassets:local
```

## CI/CD & publication GHCR

Le workflow [`.github/workflows/ci-cd.yaml`](.github/workflows/ci-cd.yaml) :
1. Vérifie `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` et `cargo fmt --all -- --check`.
2. Construit et publie l'image multi-arch (`linux/amd64`, `linux/arm64`) sur `ghcr.io/rdartus/serverassets` (`latest` sur `main`, tags semver `v*` et `sha-*`).
