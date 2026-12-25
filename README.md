# serverAssets

Serveur HTTP Rust léger (Axum 0.8 + Tokio) réunissant dans un **binaire unique** sélectionnable via `--service` (`all` | `assets` | `error`) :

- **Assets pirates (`assets`)** : SVG animés du navire pirate pour Authentik, synchronisés avec les éphémérides solaires et lunaires de Paris (`48.8566° N, 2.3522° E`).
- **Pages d'erreur (`error`)** : pages d'erreur HTTP autonomes au thème Zelda (« **This Link is dead** ») pour Traefik.

Distribué sous forme d'image conteneur statique (`distroless/static:nonroot`, multi-arch `amd64`/`arm64`).

## Modes de service (`--service` / `SERVICE`)

| Mode | Routes exposées | Fallback (routes inconnues) |
| --- | --- | --- |
| `all` *(défaut)* | `/healthz` + routes `assets` + routes `error` | Page d'erreur Zelda `404 Not Found` (HTML ou JSON) |
| `assets` | `/healthz` + routes `assets` uniquement | Texte brut `404 Not Found` |
| `error` | `/healthz` + routes `error` uniquement | Page d'erreur Zelda `404 Not Found` (HTML ou JSON) |

## Routes

### Communes
- `GET /healthz` — sonde Kubernetes (`200 OK`, `ok`)

### Service `assets` (Authentik)
- `GET /pirate-assets/pirate-scene.svg` (alias `/pirate-scene.svg`) — scène panoramique `1920x1080` animée (CSS + SMIL)
- `GET /pirate-assets/pirate-icon.svg` (alias `/pirate-icon.svg`) — icône/favicon renard pirate `512x512` (fond transparent)

Les réponses SVG incluent `Cache-Control: no-store, no-cache, must-revalidate, max-age=0` et `Pragma: no-cache`.

### Service `error` (Traefik)
- `GET /error/{code}` — page HTML ou JSON (`200 OK`, Traefik conserve le code HTTP d'origine)
- `GET /preview` — index de prévisualisation (`403`, `404`, `410`, `500`, `502`, `503`, `504`) et fichier SVG associé
- `GET /preview/{code}` — prévisualisation d'un code d'erreur

Si l'en-tête `Accept` demande explicitement `application/json` (sans `text/html` ni `*/*`), le service `error` répond en JSON :

```json
{"status":503,"title":"Service indisponible","message":"This Link is dead"}
```

### Paramètres de requête (`assets`)

| Paramètre | Défaut | Description |
| --- | --- | --- |
| `datetime` | maintenant (UTC) | Horodatage ISO-8601 (ex. `2026-12-24T01:28:00Z`) |
| `ship_x` | `SHIP_X` / `960` | Position horizontale du navire dans `pirate-scene.svg` |
| `moon_phase` | éphéméride réelle | Forçage de la phase lunaire dans `[0.0, 1.0)` (`0` Nouvelle, `0.25` 1er quartier, `0.5` Pleine, `0.75` Dernier quartier) |
| `bow_offset_x` | `-60` (HTTP) / `0` (CLI) | Décalage horizontal de la vague d'étrave (en pixels locaux du navire) |

## Options & variables d'environnement

| Option CLI | Variable | Défaut | Description |
| --- | --- | --- | --- |
| `--service` | `SERVICE` | `all` | Service(s) actif(s) : `all`, `assets`, ou `error` |
| `--serve` | — | actif | Mode serveur HTTP (option conservée pour compatibilité) |
| `--host` | `HOST` | `0.0.0.0` | Adresse d'écoute HTTP |
| `--port` | `PORT` | `8080` | Port d'écoute HTTP |
| `--ship-x` | `SHIP_X` | `960` | Position horizontale par défaut du navire (`assets`) |
| `--bow-offset-x` | `BOW_OFFSET_X` | `-60` (HTTP) / `0` (CLI) | Décalage horizontal par défaut de la vague d'étrave (`assets`) |
| `--svg-dir` | `SVG_DIR` | `/app/svg` | Dossier des SVG personnalisés (`error`) |
| `--fonts-dir` | `FONTS_DIR` | `/app/fonts` | Dossier optionnel contenant `zelda.woff2` / `zelda.ttf` / `zelda.otf` (`error`) |
| `--generate` | — | — | Génère les fichiers SVG pirates sur disque puis quitte (activé aussi par `--out-dir` ou `--mode`) |
| `--out-dir` | — | `./generated` | Dossier de sortie en mode génération |
| `--mode` | — | `all` | Asset(s) à générer (`all`, `icon`, `scene`) |
| `--datetime` | — | maintenant (UTC) | Horodatage ISO-8601 en mode génération |
| `--moon-phase` | — | éphéméride réelle | Forçage de la phase lunaire en mode génération |
| `--icon-name` | — | `pirate-icon.svg` | Nom du fichier icône généré |
| `--scene-name` | — | `pirate-scene.svg` | Nom du fichier scène généré |

## Résolution des SVG (`error`)

Pour un code HTTP donné (ex. `404`, `502`), le serveur cherche dans `--svg-dir` par ordre de priorité :

1. `{code}.svg` (ex. `404.svg`, `502.svg`)
2. `{famille}xx.svg` (ex. `4xx.svg`, `5xx.svg`)
3. `default.svg`
4. `assets/svg/default.svg` (embarqué et pré-encodé en mémoire au démarrage)

Les SVG sont intégrés en `<img src="data:image/svg+xml;base64,...">` pour rester 100 % autonomes et isolés.

## Utilisation locale

```bash
# Tests
cargo test

# Mode unifié (assets + pages d'erreur)
cargo run -- --port 8080 --svg-dir ./assets/svg

# Mode isolé (un seul service)
cargo run -- --service assets --port 8080
cargo run -- --service error --port 8081 --svg-dir ./assets/svg

# Génération de fichiers SVG pirates
cargo run --release -- --generate --out-dir ./generated --datetime 2026-12-17T22:45:00Z --ship-x 1180

# Image Docker (1 image pour tous les modes)
docker build -t serverassets:local .
docker run --rm -p 8080:8080 -e SERVICE=all -e SHIP_X=1180 serverassets:local
docker run --rm -p 8081:8080 -e SERVICE=error serverassets:local
```

## CI/CD & publication GHCR

Le workflow [`.github/workflows/ci-cd.yaml`](.github/workflows/ci-cd.yaml) :
1. Vérifie `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` et `cargo fmt --all -- --check`.
2. Construit et publie l'image multi-arch (`linux/amd64`, `linux/arm64`) sur `ghcr.io/rdartus/serverassets` (`latest` sur `main`, tags semver `v*` et `sha-*`).
