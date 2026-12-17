# Planer nauczyciela (Teacher's planner)

A planning assistant for teachers in Polish schools. From a class, a subject and a topic it prepares the year plan, the lesson plan and the
lesson's materials (study note, worksheet, test, slides, answer key), tied to the official Polish core curriculum. The teacher sees each
proposal first, changes it, and approves it. The interface and the materials are in Polish; the interface also has an English version.

**State: a working prototype (alpha), tested with one practising teacher. Not for production, and not for real pupils' data.**

## What makes it different
- **It can run without the cloud.** The text model can be a local one; the prototype is used with the Polish model Bielik on an ordinary
  laptop. A school or teacher can also use their own Claude or OpenAI key, or paste answers from their own chat.
- **The curriculum is data, not the model's memory.** `data/podstawa/` holds 150 official texts with about 11,600 requirements.
- **No names of pupils.** Pupils open a lesson with a class code; those who hand in homework use a register number and a PIN.

## What is here
| Folder | Contents |
|---|---|
| `backend/` | Rust workspace: `bins/portal` (web server and API), `bins/gateway` (the only part that talks to a model), `bins/portalctl` (administration), `crates/` (domain, database, prompts and checks, export to Word, PDF and PowerPoint, licences), `migrations/` |
| `frontend/` | SvelteKit (Svelte 5), built to static files; texts in `src/lib/i18n/` |
| `data/` | the curriculum, a fictional demo class, sample year plans for the import tests |
| `deploy/` | Dockerfile, the app's `compose.yml`, the development toolbox `compose.dev.yml`, `.env.example` |
| `kit/` | the laptop kit: start files for Mac, Windows and Linux, and the script that builds it |
| `materials/build/` | the tools that read the curriculum out of the official journal |

## Run it
Docker with Compose is all you need. The default model is `mock`: fixed sample answers, no key, no cost.

1. Build the images and make a licence key pair. Keep the private key out of the repository.
```bash
cd deploy
cp .env.example .env
docker compose build
docker compose run --rm --no-deps portal portalctl keygen
```
2. In `deploy/.env` set both passwords, `AI_KEY_SECRET`, and `PORTAL_LICENCE_PUBKEYS=<key id>:<public key>`. Then start it and make a school:
```bash
docker compose up -d
docker compose exec portal portalctl create-school --name "Demo"
docker compose exec portal portalctl create-user --school-id <id> --email admin@example.org --name "Admin" --role school_admin
```
3. Issue a licence (the private key is read from the standard input and not stored) and install the code it prints:
```bash
docker compose exec -T portal portalctl issue --key-id <key id> --private-key-file /dev/stdin --school-id <id> \
  --school-name "Demo" --from 2026-09-01 --to 2027-08-31 < private.key
docker compose exec portal portalctl install-licence --code <code>
```
The portal is on port 5190. Sign in with the temporary password that `create-user` printed.

For a local model set `LLM_PROVIDER=openai`, `LLM_BASE_URL` to an OpenAI-compatible server (llama.cpp, for example) and
add `LLM_JSON_MODE: grammar` to the gateway's environment in `deploy/compose.yml`. Models are not part of this code and have licences of their own.

## Tests
```bash
docker compose -f deploy/compose.dev.yml up -d
docker exec planer-rust bash -c 'cd /src/backend && cargo test && cargo clippy --all-targets'
docker exec planer-node sh -c 'cd /src/frontend && npm ci && npm run check && npm test'
```

## Good to know
- Parts that touch pupils' data (homework, adaptation, grading, class lists) are behind `FEATURE_...` switches, off by default. They wait for a
  legal review; `COMPLIANCE-REVIEW` in the code marks the places.
- What a model writes can be wrong. The app checks form, counts, keys and curriculum codes, not whether a fact is true. The teacher reads it.
- Comments in the code carry dates and "Phase" numbers: they say why something is the way it is. The phase documents are not included.

## Licence
The code is free software under the **GNU Affero General Public License, version 3** (`AGPL-3.0-only`); the full text is in
`LICENSE`. You may use, study, change and share it. If you change it and let others use it over a network - a school server, a hosted
service - you must offer them the source of your version under the same licence.

Not covered by this licence: the curriculum texts in `data/podstawa/` are official documents (Polish law, Journal of Laws), which copyright does
not protect; the poem in the demo class is in the public domain; language models are not part of this code and have licences of
their own.
