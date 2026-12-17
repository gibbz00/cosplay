# Cosplay - A pure async Rust Wayland Client and Server Framework (WIP)

[![brainmade.org](https://img.shields.io/badge/brainmade.org-000000?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxZW0iIGhlaWdodD0iNzkiIHZpZXdCb3g9IjAgMCA2NyA3OSIgZmlsbD0ibm9uZSI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTUyLjYxMiA3OC43ODJIMjMuMzNhMi41NTkgMi41NTkgMCAwIDEtMi41Ni0yLjU1OHYtNy42NzdoLTcuOTczYTIuNTYgMi41NiAwIDAgMS0yLjU2LTIuNTZWNTUuMzE1bC04LjgyLTQuMzk3YTIuNTU5IDIuNTU5IDAgMCAxLS45ODYtMy43MWw5LjgwNy0xNC43MTR2LTQuMzVDMTAuMjQgMTIuNTk5IDIyLjg0MyAwIDM4LjM4OCAwIDUzLjkzMiAwIDY2LjUzNCAxMi42IDY2LjUzOCAyOC4xNDNjLS42MzIgMjcuODI0LTEwLjc2IDIzLjUxNi0xMS4xOCAzNC4wNDVsLS4xODcgMTQuMDM1YTIuNTkgMi41OSAwIDAgMS0uNzUgMS44MSAyLjU1IDIuNTUgMCAwIDEtMS44MDkuNzVabS0yNi43MjMtNS4xMTdoMjQuMTY0bC4yODYtMTQuNTQyYy0uMjYzLTYuNjU2IDExLjcxNi04LjI0MyAxMS4wOC0zMC43MzQtLjM1OC0xMi43MTMtMTAuMzEzLTIzLjI3MS0yMy4wMzEtMjMuMjcxLTEyLjcxOCAwLTIzLjAyOSAxMC4zMDctMjMuMDMyIDIzLjAyNXY1LjExN2MwIC41MDYtLjE1IDEtLjQzIDEuNDJsLTguNjMgMTIuOTQxIDcuNjQ1IDMuODJhMi41NTkgMi41NTkgMCAwIDEgMS40MTUgMi4yOTF2OS42OTdoNy45NzRhMi41NTkgMi41NTkgMCAwIDEgMi41NiAyLjU1OXY3LjY3N1oiLz48cGF0aCBmaWxsPSIjZmZmIiBkPSJNNDAuMzcyIDU4LjIyMlYzOC45MzRjLjExOCAwIC4yMzcuMDE4LjM1NS4wMTggOS43NjktLjAxMiAxNy4wNS05LjAxMiAxNS4wMjItMTguNTY3YTIuMzY2IDIuMzY2IDAgMCAwLTEuODIxLTEuODIyYy04LjEwNi0xLjczLTE2LjEyMSAzLjI5Mi0xOC4wOTggMTEuMzQxLS4wMjQtLjAyNC0uMDQzLS4wNS0uMDY2LS4wNzNhMTUuMzIzIDE1LjMyMyAwIDAgMC0xNC4wNi00LjE3IDIuMzY1IDIuMzY1IDAgMCAwLTEuODIxIDEuODJjLTIuMDI4IDkuNTU1IDUuMjUyIDE4LjU1NCAxNS4wMiAxOC41NjguMjM2IDAgLjQ5Mi0uMDI4LjczOC0uMDR2MTIuMjEzaDQuNzMxWm0yLjgzOS0zMi4xNDNhMTAuNjQ2IDEwLjY0NiAwIDAgMSA4LjEyNC0zLjEwNmMuMzUgNi4zNC00Ljg4OCAxMS41NzctMTEuMjI4IDExLjIzYTEwLjU4IDEwLjU4IDAgMCAxIDMuMTA0LTguMTI0Wk0yNy40MDMgMzguMTkzYTEwLjYwNyAxMC42MDcgMCAwIDEtMy4xMTgtOC4xMjNjNi4zNDQtLjM1OCAxMS41ODcgNC44ODYgMTEuMjI4IDExLjIzLTMuMDIzLjE2OS01Ljk3My0uOTYxLTguMTEtMy4xMDdaIi8%2BPC9zdmc%2B)](https://brainmade.org/)
[![ci_status](https://img.shields.io/github/actions/workflow/status/gibbz00/cosplay/ci.yaml?style=for-the-badge)](https://github.com/gibbz00/cosplay/actions/workflows/ci.yaml)
[![codecov](https://img.shields.io/codecov/c/gh/gibbz00/cosplay?token=LSCR1IVCXH&style=for-the-badge)](https://codecov.io/gh/gibbz00/cosplay)
[![license](https://img.shields.io/github/license/gibbz00/cosplay.svg?style=for-the-badge)](https://github.com/gibbz00/cosplay/blob/main/LICENSE.md)
[![crates_io](https://img.shields.io/crates/v/cosplay-client-core.svg?style=for-the-badge)](https://crates.io/crates/cosplay-client-core)
[![docs_rs](https://img.shields.io/docsrs/cosplay-client-core/latest.svg?style=for-the-badge)](https://docs.rs/cosplay-client-core)

Cosplay aims to be a full actor based wayland protocol implementation intended for both server and client applications.
Currently, only the client side runtime has been released.

### Some background

The point of this project is to be the first step in the author's goal to explore GUIs built on top of async/await.
"Simple" timers and network requests have always felt like and after-thought in many of todays Rust UI frameworks.
It may very well be a result from most of them being built upon the same winit, calloop and wayland-rs stacks, all of which rely on similar shared-state patterns.
Patterns which then cause friction with async tasks and message passing runtimes such as tokio.

I'm far from the first to explore these topics, so for that I instead refer to some excellent notgull writings:

* [async/await versus the Calloop Model](https://notgull.net/calloop/)
* [A Proposal for an asynchronous Rust GUI framework](https://notgull.net/async-gui/)
* [Announcing async-winit](https://notgull.net/async-winit/)

The name cosplay was chosen from wordplay with compositor and display.

### Why not `wayland-rs`?

Cosplay mainly tries to improve upon `wayland-rs` and `smithay` in the following ways:

* Imperative API with more control in when and how to process requests and events.
  That is, no [`Dispatch`](https://docs.rs/wayland-client/latest/wayland_client/trait.Dispatch.html)
  trait using shared application state.

* Generated source code is pre-packaged into crates. This removes the need to
  fetch any XML and run a scanner (with it's dependencies) in every wayland
  project. The generated source code is inspectable, LSP-friendly, an readable
  on docs.rs. (Unlike wayland-rs which generates the protocol code through
  a proc-macro.)

Some points are of course more so a matter of taste.

## `crates/` Directory Structure

```
crates
├── wire
│   ├── ancillary - Declares Sans-IO traits for passing file descriptors.
│   ├── codec - Sans-IO wire format implementation. Serialize and desiralize messages into Rust structs.
│   └── net - Unix socket wrappers implementing the ancillary traits.
├── codegen
│   ├── xml - Generator agnostic deserializer of Wayland XML protocol definitions.
│   ├── generator - Source code generator of cosplay-codec implementations using parsed XML definitions.
│   └── scanner - CLI utility combining cosplay-xml and cosplay-generator.
├── protocols
│   └── ... - Crates generated with cosplay-scanner.
├── agent - Common items shared between client and server crates.
├── server - (TODO)
└── client
    ├── core - Core client runtime and base object handles (registry and sync).
    ├── wayland - Encapsulated wayland core protocol handles.
    └── xdg-shell - Encapsulated xdg-shell protocol handles.
```


## Further reading

* [Contributing](./CONTRIBUTING.md)
* [Code of conduct](./CODE_OF_CONDUCT.md)
* [Security policy](./SECURITY.md)
---
