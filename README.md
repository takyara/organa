# Organa

A cross-platform organizer for personal life, work and school — tasks, calendar, notes and class schedules — written in Rust.

Your data stays yours: every device keeps a local database, and devices sync **end-to-end encrypted** through a server **you host yourself**. No third-party cloud.

> **Status:** early development. The core data layer (tasks + SQLite storage) is done; the UI and sync are next. See the [roadmap](#roadmap).

## Goals

- **One codebase, five platforms** — Windows, macOS, Linux, Android and iOS, built with [Dioxus](https://dioxuslabs.com).
- **Local-first** — the app works fully offline; sync is an add-on, not a requirement.
- **Self-hosted, end-to-end encrypted sync** — the server only ever stores ciphertext; keys never leave your devices.
- **Bring your calendars** — subscribe to or sync external calendars (Google, CalDAV, Proton via ICS link), or import a one-off `.ics` file.
- **Import from other apps** — Notion, Obsidian and others, through a pluggable importer interface.

## Architecture

```
organa/
├── core/     Data model, SQLite storage, encryption, importers   (library)
├── server/   Self-hosted sync relay — stores encrypted blobs only (planned)
└── app/      Dioxus UI for desktop and mobile                     (planned)
```

| Decision | Why |
|---|---|
| **UUID v7** ids generated on the device | Create items offline without id collisions; ids sort by creation time. |
| **`updated_at` on every record** | Last-writer-wins conflict resolution during sync (may evolve to CRDTs). |
| **Soft deletes (tombstones)** | Deletions propagate to other devices instead of being resurrected by sync. |
| **`(provider, external_id)` unique index** | Re-importing the same calendar or file never creates duplicates. |
| **Append-only schema migrations** | The local database upgrades in place without data loss. |
| **UI-agnostic `core` crate** | All logic is testable without a UI, and the UI framework stays swappable. |

## Getting started

Requires a recent stable [Rust toolchain](https://rustup.rs).

```sh
cargo test --workspace
cargo clippy --workspace
```

## Roadmap

- [x] Core: tasks and local SQLite storage
- [ ] Desktop UI (Dioxus): tasks, notes, calendar, class schedule
- [ ] `.ics` file import
- [ ] End-to-end encryption and self-hosted sync server
- [ ] Connected calendars: ICS subscriptions, Google Calendar, CalDAV, Microsoft 365
- [ ] Android and iOS builds
- [ ] Importers for Notion, Obsidian and more

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
