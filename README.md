# InstaGrabber

Native Instagram media downloader built with **Rust + Tauri v2 + React**.
The Rust core is presentation-agnostic; the React app is a full desktop
interface: a sidebar, a contact-sheet grid, a post inspector, a download queue
and a command palette, with light and dark themes.

## What works

- Parse Instagram profile, post, reel and share URLs (and bare usernames /
  shortcodes) into a canonical target.
- Fetch profile metadata: avatar (including HD), full name, bio, external
  links, followers, following, post count, verification and privacy flags.
- Fetch the profile grid and paginate through posts. Signed out, the grid comes
  from the profile embed payload (the newest posts); a session cookie unlocks
  the full grid and pagination.
- Fetch a post or carousel with every known media rendition and pick the
  largest image / video automatically.
- Cache remote thumbnails and avatars on disk and return local file paths
  (displayed through Tauri's asset protocol, no base64 over IPC).
- Download media concurrently with progress streaming, cancellation, safe
  filenames, per-post grouping and partial-file cleanup.
- Persist settings (download folder, concurrency, cache ceiling) in the app
  config directory.

## Repository layout

```
crates/instagrabber-core/   Pure Rust core, no Tauri dependency
  src/instagram/            URL parsing, endpoints, fetch strategies, parsers
  src/model/                Serialized domain types (the IPC contract)
  src/cache/                Disk-backed media cache
  src/download/             Download manager, naming, progress events
  src/service.rs            Application facade with metadata caching
  src/http.rs               HTTP client, retry/backoff, rate limits, cookies
src-tauri/                  Thin Tauri adapter (commands, state, settings)
src/
  components/               shell, home, profile, post, downloads, settings, command, ui
  hooks/                    theme, settings, recents, hotkeys, toasts
  lib/                      typed IPC wrappers, formatters, download store
  styles/                   design tokens and the base layer
```

Keeping the core independent means a CLI, a test harness, or a second UI can
reuse the same networking and download engine without changes.

## Interface

Warm paper in light mode, a darkroom in dark mode, and one vermilion accent
that only marks live state: the active view, selection, progress, focus. Every
other surface is neutral so the photographs carry the colour. Tokens live in
`src/styles/tokens.css`; the theme is stored in `localStorage` and mirrored to
the native window so the titlebar matches.

Shortcuts: `⌘K` commands, `⌘1` library, `⌘2` downloads, `⌘3` settings, `⌘,`
settings, `Esc` closes the preview or leaves selection mode.

## Requirements

- Rust 1.82+ (edition 2021)
- Node.js 20+
- Platform prerequisites for Tauri v2
- For development: `npm install`, then `npm run tauri dev`

## Build

```bash
npm install
npm run build          # TypeScript + Vite production bundle
cargo test --workspace
cargo clippy --workspace --all-targets
npm run tauri build    # desktop bundle
```

## Instagram limits and quality

Instagram does not expose true camera originals through its public web API.
"Original quality" here means **the highest-resolution rendition Instagram
returns to a logged-out (or logged-in) web client**, which is normally the
full-size JPEG served by the CDN. The parser keeps every known candidate and
selects the largest by pixel area; videos select the rendition with the largest
dimensions/bitrate.

Instagram aggressively rate-limits unauthenticated traffic:

- Profile metadata usually works through several fallbacks (web profile API,
  profile HTML, embed HTML, Open Graph).
- Post metadata falls back through API/GraphQL shapes, embed HTML, the post
  page, and oEmbed. Reduced fallbacks are marked with `isPartial: true` and
  carry warnings.
- Grid pagination and private content generally require a session cookie.

### Optional session cookie

Set `INSTAGRAM_SESSION_ID` (or `IG_SESSIONID`) before launching, or call the
`set_instagram_session` command at runtime. The value is kept in memory only and
is never written to disk. Only the `sessionid` cookie value is needed.

## Command surface

All commands accept/return camelCase fields and reject with a stable error
shape:

```ts
interface CommandError {
  code: string;        // e.g. "profileNotFound", "rateLimited", "authRequired"
  message: string;
  retryable: boolean;
  retryAfterMs?: number;
}
```

| Command | Purpose |
| --- | --- |
| `resolve_input` | Parse a pasted URL/username without network access |
| `fetch_target` | Resolve and fetch either a profile or a post |
| `fetch_profile` | Profile metadata + first page of posts |
| `fetch_profile_posts` | Paginate the profile grid |
| `fetch_post` | One post/carousel with all renditions |
| `cache_image` | Download a thumbnail/avatar into the local cache |
| `get_cache_stats` / `clear_cache` | Inspect or clear the media cache |
| `start_download` | Start a cancellable batch; progress via `Channel` |
| `cancel_download` / `active_downloads` | Cancel or list jobs |
| `get_settings` / `update_settings` | Read/update persisted settings |
| `get_default_download_dir` / `pick_download_directory` | Folder selection |
| `set_instagram_session` / `session_status` | Manage the in-memory cookie |
| `app_info` | Version and platform info |

TypeScript contracts live in `src/lib/types.ts`; typed wrappers live in
`src/lib/ipc.ts`.

### Download progress

`start_download` returns a job id immediately and streams
`batchStarted`, `itemStarted`, `itemProgress`, `itemCompleted`, `itemFailed`,
`itemCancelled` and `batchCompleted` events over a Tauri channel. Duplicate job
ids are rejected; cancellation is cooperative and in-flight items remove their
temporary `.part` files.

## Security notes

- Media URLs are restricted to Instagram CDN hostnames to prevent SSRF.
- Response sizes and file sizes are capped (`HttpConfig::max_media_bytes`).
- Filenames are sanitized and deduplicated; carousel items never escape the
  chosen output directory.
- The asset protocol is scoped to the app cache directory only.

## Next steps (UI)

The frontend is deliberately a placeholder. The intended next iteration is a
profile view with avatar, bio, follower/following counts and a post grid, plus
at least two independent visual styles. Both styles should consume
`src/lib/ipc.ts` only, keeping the backend unchanged.
