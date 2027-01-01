# Updates from the window

Asked by the person on 30 December 2026: the program finds the new releases on GitHub by itself and updates cleanly, without a server, downloading only what changed.

## What the person sees

- The program checks GitHub for the last release automatically every 10 minutes while the window is open (and at launch when due). Without the network, nothing is said.
- A newer version shows a band at the top of the first page: its number, the megabytes to download, "Voir les nouveautés" (the notes of the release), "Mettre à jour" and "Plus tard". "Plus tard" hides that version; the next one is shown again.
- "Mettre à jour" opens a dedicated waiting screen with animated progress, a 3-step checklist (Ed25519 signature, changed files download, automatic restart), "Continuer en arrière-plan" and "Arrêter". Nothing in use is touched.
- Once ready: "Redémarrer maintenant". The button waits while a video is being made. Motion Studio closes, displays the waiting screen, exchanges the folders, and opens again in the new version, with its window.
- **Réglages > Mises à jour**: the version on this computer, "Vérifier automatiquement (toutes les 10 min)" (on or off), and "Chercher maintenant". The status bar also shows active update status and re-opens the waiting screen on click.
- Films, projects, settings, the database and the atelier are never in the folder of the program (`places.rs`): an update cannot touch them. A file a person put inside the program folder is moved to `fichiers-gardes/`, as the installer does.

`MDE_SANS_MISE_A_JOUR=1` turns the automatic look off on a computer. A trial driven by a test, a program built from the repository, or a version that is not a number (`essai-12`) never installs anything.

## How it works

```
release                         program
MotionStudio-<os>.json   ──►   1. checks the signature with the key built into it
MotionStudio-<os>.json.sig      2. compares each line with its folder (size, then SHA-256)
MotionStudio-<os>.pack   ──►   3. fetches only the parts of the pack it lacks (HTTP Range)
                                4. checks each file, prepares .nouveau beside the program
                                5. at the restart, exchanges .nouveau and the folder
```

- **The list** (`crates/ms-maj/src/manifeste.rs`): for each file of the package, its path, size, SHA-256, whether it is a program to start (Linux), and its place in the pack. `version.txt` and `installation.txt` are not in it: the program writes them, as the installer does.
- **The pack**: the files one after the other, each compressed apart with zstd (level 19, 64 MB window at most). One file can be read alone. Two needed parts closer than 256 KB are fetched in one request. When more than half of the pack changes, it is fetched whole, in one request.
- **The signature** (`cle.rs`): Ed25519, over the exact bytes of the list. The public key is `crates/ms-maj/cle-publique.txt`, built into the program. A list that is unsigned, signed by another key, changed after signing, for another system, for another version than the release, or for a version not newer than the one running, is never installed: the band then offers the page of the release instead. A signature that does not match is said in red.
- **GitHub** (`github.rs`): `releases/latest` of the public repository, no key, 60 requests an hour per computer. Only addresses of `github.com`, `api.github.com` and `*.githubusercontent.com` are followed, redirects one by one. The certificates are Mozilla's, not the system's: a network that re-signs sites cannot pass for GitHub.
- **Ready beside** (`prepare.rs`): `.nouveau` receives a second name of each unchanged file (a hard link, else a copy) and the downloaded ones, each checked against the list. Any failure removes `.nouveau`; the running program stays as it was.
- **The exchange** (`place.rs`, moved from `ms-colis` so that the installer and the update share it): the same swap as the installer, which an interruption heals at the next try.
  - Windows locks a running program. The window copies the `Desinstaller.exe` of the new version (it is in the list) to the temporary folder and starts it with `--appliquer --dossier <folder> --relancer`. It closes Motion Studio the way the installer does (`Local\MotionStudio.Quitte.<pid>`), exchanges the folders, updates the version in the Windows list of programs, starts `MotionStudio.exe --open`, and erases its own copy.
  - Linux: the window exchanges the folders itself, starts a shell that waits for this process to end, then closes its window; the shell starts the new `MotionStudio` with the same options and `--open`.
- **Settings**: `mise-a-jour.json` in the data folder (`auto`, `vu`, `ignoree`).

## Release

- `pipeline.yml`, Fabriquer: after `make-package.mjs`, `target/release/manifeste paquet/MotionStudio <os> MotionStudio-<os>` writes the list (without version) and the pack. On Windows `--en-plus Desinstaller.exe=target/release/MotionStudio-Installer.exe` adds the helper: it is the installer without its parcel, byte for byte the file a full install puts. Both go in the artifact with the zip.
- `preparer-release`: after the zips, `scripts/signe-manifeste.mjs --version <x.y.z> --cle-publique crates/ms-maj/cle-publique.txt` writes the version in each list and signs it with the secret `MDE_CLE_MISE_A_JOUR`. Since 0.7.7, when `cle-publique.txt` holds a key, the release **stops** if the secret is missing or is not the pair of that key: the programs would refuse those lists. Only while the file holds no key do the lists go out unsigned, with a warning. The rehearsal of `pipeline.yml` has no secret: it runs the action with `repetition: true`, which only warns.
- A line of a list may not name a device of Windows (`CON`, `NUL`, `COM1`, `lpt9.log`…): such a file can be neither written nor moved, and would stop the exchange of folders (`manifeste::reserve`).
- `release.yml` publishes the lists, their `.sig` and the packs only when they are signed.

## What the owner does once

1. On their own computer, in the repository: `node scripts/cle-mise-a-jour.mjs`. It writes the public key in `crates/ms-maj/cle-publique.txt` and the private key in `~/.motion-studio/cle-mise-a-jour.txt` (outside the repository). Keep a copy of that file in a safe place: whoever has it can make every program install anything, and losing it means the programs already installed accept no update from here (a manual install of the next version brings a new key).
2. Put the private key in the secret of the repository: `gh secret set MDE_CLE_MISE_A_JOUR --repo inovachrist-eng/motion-design-everything < ~/.motion-studio/cle-mise-a-jour.txt`, or GitHub > Settings > Secrets and variables > Actions.
3. Commit `crates/ms-maj/cle-publique.txt`. The next release carries the key: it is installed by hand once (the versions before it do not know how to update). From then on, each release installs from the window.

## Tests

- `cargo test -p ms-maj`: version order, lists that lead out of the folder or the pack, signature good, changed, missing, foreign (a list signed by `scripts/signe-manifeste.mjs` with a test key, so Node and Rust agree), the choice of what to download, a whole update on the disk (only the changed files read, hard links kept, program files executable, the folder identical to a fresh install, files of the person set aside), a damaged pack and a change of mind that leave the program as it was, and the whole pack in one request.
- `cargo test -p ms-maj --test reseau -- --ignored`: the real `releases/latest`, and two parts of a file of the release read alone. A network that re-signs sites gives its certificates with `MDE_CERTIFICATS=<bundle.pem>`.
- `node --test scripts/signe-manifeste.test.mjs`: version, signature, refusal without the key under `--exige`, and fail-closed errors when `--cle-publique` is missing its path, points to a non-existent file, or does not match the secret.
- `crates/ms-colis/src/place_tests.rs`: the former tests of `place.rs`, with real parcels (Windows).
- `crates/ms-colis/src/travail.rs` (Windows): `applique` puts a ready `.nouveau` in place and writes the version in the list of Windows; a missing or unfinished `.nouveau` leaves the program that runs.
- `crates/ms-maj/src/bascule.rs` (Linux): the same exchange, then the shell that starts the program again with its arguments once the old one has left.
- `crates/ms-app/src/nouvelle.rs`: the states of the window (up to date, no network, a version ignored, download, ready, stopped, failed).

Not yet tried: a real update from one published release to the next, on Windows and on Linux. It needs two releases that carry the lists.

## Not done, on purpose

- Binary patches inside a changed file (bsdiff, zstd dictionaries): a changed program is downloaded whole. The big files (Node, FFmpeg, the browser) rarely change.
- Rust programs are rebuilt at each release, so `MotionStudio`, `moteur-3d` and `mde-lang` are downloaded each time even when their code did not change.
