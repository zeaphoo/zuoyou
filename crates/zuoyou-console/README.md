# zuoyou-console

A native desktop **frontend** for the `zuoyou-mgr` trading management service, written in Rust using
[GPUI](https://www.gpui.rs/) and [gpui-component](https://longbridge.github.io/gpui-component/).

It provides the same functionality as the `web/` React dashboard (login, agents,
trades, dashboard summary, freqtrade start/stop), but rendered natively via GPUI.

## Architecture

```
┌──────────────────┐      HTTP / JSON       ┌─────────────────┐
│  zuoyou-console  │  ───────────────────▶  │    zuoyou-mgr   │
│  (GPUI desktop)  │  ◀───────────────────  │  (axum REST API)│
└──────────────────┘                        └─────────────────┘
```

The console is a pure client – it does not touch the database. All state is
loaded from `zuoyou-mgr`'s REST endpoints (the same ones the web UI uses).

## Configuration

The backend URL is read from the `ZUOYOU_MGR_URL` env var
(default: `http://127.0.0.1:5100`).

```bash
export ZUOYOU_MGR_URL=http://127.0.0.1:5100
cargo run -p zuoyou-console
```

## Assets

This crate depends on `gpui-component-assets`, which bundles the default
`gpui-component` icon set. They are registered with the GPUI application via

```rust
gpui_platform::application().with_assets(gpui_component_assets::Assets)
```

so no extra file copying is required.

## Notes on `gpui` versioning

`gpui` / `gpui_platform` are pulled directly from the `zed-industries/zed`
repository and their API is still evolving. If compilation breaks against a
newer `main`, pin both `gpui` and `gpui-component` to a known-good revision.
