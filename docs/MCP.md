# Local agent analysis and plans

The adapter implements authenticated analysis, exact recycling, cross-volume transfer and restoration plans, and execution/cancellation requests to the open Windows desktop. Humans review and approve each exact plan in Voldiq. Agent tools can request execution and cancellation. Full elevated/Shell acceptance through the agent route remains manual.

## Transfer proposals

`voldiq_plan_prepare_offload` accepts `snapshot_id`, exact `node_ids`, an existing absolute `destination` directory and `originals` set to `keep` or `recycle_after_verification`. The CLI equivalent is `plan offload <snapshot_id> <JSON node IDs> <JSON request>` where the request contains `destination` and `originals`. Source and destination need explicit current authorization. The destination volume root also needs authorization before its capacity is disclosed; a folder grant is insufficient and no policy is expanded automatically.

This call records a proposal in Voldiq state. It does not copy or modify source/destination files. Recycle manifests retain schema 2 and their string action. New transfers use schema 5 with exact flat names, native folder/volume identity, capacity estimate/reserve, an explicit NTFS basic metadata profile and a bounded four-hour active lifetime, separate from the two-minute approval start deadline. Schema-3/4 proposals remain readable without silently acquiring new evidence. The current copy profile requires NTFS and rejects unsupported streams, extended attributes and special file profiles. Basic creation/modification dates and DOS flags do not establish full restoration or preserve security/link relationships. No overwrite, original deletion or immediate free-space claim is implied.

In Cleanup → Agent plans, review the exact destination and what happens to the originals. Windows shows a separate confirmation containing the action and manifest hash. The approving desktop grants one start within two minutes. The connection must submit an execution request with the same hash before expiry. The worker checks current credentials, policy, material evidence and capacity and consumes the grant once. Historical planning-only proposals remain readable and require a fresh proposal to execute. Actual cross-volume, elevation and device disconnect/reconnect acceptance remain pending.

## Restore proposals

`voldiq_plan_prepare_restore` accepts a fresh archive `snapshot_id`, this connection's `transfer_plan_id` and original catalogue `node_ids`. The CLI equivalent is `plan restore <archive_snapshot_id> <JSON request>` with `transfer_plan_id` and `node_ids`. These original IDs select historical records; the new manifest uses current file IDs and native evidence from the archive snapshot. Both the archive and original folders/volumes need current explicit scope. A catalogue or old approval never supplies current permission. Reading owned historical material may use updated permissions or credentials; approval/execution still require a new immutable proposal with its own current binding.

Restore proposals bind the transfer hash, confirmed publication, each archive's full identity, recorded BLAKE3 and bytes, original basic metadata and exact destinations. The default `on_collision: "fail"` returns `restore_collision` when an original name is occupied and retains schema 6. Set `on_collision: "keep_both"` in the MCP call or CLI JSON for a schema-7 proposal. Voldiq chooses a free name such as `report (restored 1).pdf` in the existing original parent and records it in `groups[].outputs`. It preserves the original path in `files[].original_path`. Review the actual output before approving any future copy. A later collision requires a fresh proposal.

Restoration keeps the archive and uses only existing original parents whose current identities and ancestry match the record. Required capacity covers all folder groups on the original volume with one shared 16 MiB reserve. An unknown original creation date is shown explicitly, with the observed archive creation date used for the new copy. Preparing updates the proposal catalogue and checks file metadata. A restore plan must obtain its own approval before execution. Positive cross-volume restoration remains pending.

On Windows, the name check uses `OPEN_EXISTING` with metadata access and reparse-point processing disabled. It regards an occupied file or directory as a conflict and propagates lookup errors other than `ERROR_FILE_NOT_FOUND`. [CreateFileW](https://learn.microsoft.com/en-us/windows/desktop/api/fileapi/nf-fileapi-createfilew)

The archive is resolved through its fresh scoped scan and full recorded directory identity, without reopening the old archive drive-letter path. Original parent paths are rebased using a bounded read of the captured volume GUID's current drive-letter mounts, then authorized and compared against the whole recorded native parent ancestry. No volume is mounted and no directory reparse point is followed. Physical disconnect/reconnect and changed-letter device acceptance remain pending; a stale-letter owned fixture exercises the resolver without changing any real drive mapping.

## Build and verify

```powershell
cargo build --release -p voldiq-headless
cargo test -p voldiq-headless
```

The executable is `target/release/voldiq-cli.exe`, separate from the desktop `voldiq.exe`. Its normal dependency tree includes `voldiq-core` and the official [`rmcp` Rust SDK](https://github.com/modelcontextprotocol/rust-sdk), locked to 3.8.0. It has no Tauri, WebView or production Node dependency. The SDK handles standard MCP negotiation; the retained SDK-client fixture verifies a real stdio handshake and tool calls against the executable. Broader client-version compatibility is not yet certified.

In the desktop application, open Settings, then Agents and permissions. Enter a connection name, allowed existing folders, optional exclusions and limits. Scanning, content reading, planning and execution requests are separate permissions. Export, content, planning and execution are off by default. Review the separate native confirmation dialog. Voldiq reveals the credential once for you to save in the client environment. The section lists connections and their last use, and provides rotation and revocation. This UI is source-checked; native interaction acceptance remains manual. The CLI and MCP do not expose provisioning, rotation or approval grants. Do not create credentials by editing a database or configuration file.

## Interactive console

Run the executable without arguments in an interactive terminal or run `voldiq-cli console`. Use the numbered menu to scan a folder, search a snapshot, see duplicate or cleanup candidates, list authorized volumes or find snapshot IDs. Enter `?` for the menu, `H` for the shell command reference or `0` to exit. The menu uses the connection from `VOLDIQ_AGENT_TOKEN` and accepts `--state <directory>` before `console`.

The tilted mark rotates slowly while the home prompt is idle in a supported Windows console. It pauses at the first keypress so the usual line editor handles the command. Use `console --no-motion` or set `VOLDIQ_REDUCE_MOTION` for the static mark. The Windows accessibility preference and redirected output also select the static mark. Set `NO_COLOR` for monochrome output. Shell commands and `--help` emit versioned JSON. The MCP stdio command writes the protocol to stdout.

## Connect a stdio client

Supply a separately human-provisioned connection credential through the client's process environment as `VOLDIQ_AGENT_TOKEN`. Never put it in arguments, Git, logs or reports. Each connection has its own credential and explicit root/exclusion/capability/limit policy. Revocation and rotation take effect on subsequent calls, including an already connected client.

Generic launch contract:

```text
command: absolute path to voldiq-cli.exe
args: ["mcp", "serve", "--stdio"]
environment: forward VOLDIQ_AGENT_TOKEN securely from the local environment
```

Default state is the desktop's `%LOCALAPPDATA%/io.voldiq.desktop` directory. Tests and portable deployments can supply `--state <directory>` before the command. Separate state has separate credentials, jobs and snapshots; it does not inherit access from another registry.

For Codex, merge this entry into your existing MCP configuration. The example was checked against the guide, configuration reference and installed `codex mcp add --help` on 2026-11-29. [Codex stdio guide](https://learn.chatgpt.com/docs/extend/mcp?surface=cli) · [Configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference)

```toml
[mcp_servers.voldiq]
command = 'C:\absolute\path\voldiq-cli.exe'
args = ["mcp", "serve", "--stdio"]
env_vars = ["VOLDIQ_AGENT_TOKEN"]
```

The Codex process that launches the server must already have `VOLDIQ_AGENT_TOKEN` in its environment. Use `env_vars` to forward its name. Keep the credential value outside the configuration file and command arguments. Review the new entry without changing other servers or approval settings.

## Tools and limits

| Tool | Capability | Result |
|---|---|---|
| `voldiq_capabilities` | Metadata | Actual permissions, limits and execution availability |
| `voldiq_scan_start` | Scan; metadata needed to read completion | Persistent job ID; one shared scan lease |
| `voldiq_job_get` | Metadata, plus ReadContent for duplicate jobs | Owner-scoped job, progress, terminal state, snapshot ID |
| `voldiq_job_cancel` | Scan for scans or Metadata and ReadContent for duplicate jobs | Cooperative cancellation of an active owned job |
| `voldiq_stats` | Metadata | Indexed logical bytes, unique known allocation or null, counts and coverage |
| `voldiq_space_account` | Metadata | Scoped indexed allocation, logical path bytes, cloud/reparse metadata, accounting and coverage; whole-volume context and residual withheld |
| `voldiq_volumes` | Metadata | Page of granted whole Windows volumes with timestamped space measurements and explicit unavailable values |
| `voldiq_query` | Metadata | Bounded page with shared structured filters and advanced expression |
| `voldiq_applications` | Metadata | Recorded Windows application claims over scoped indexed files, paged with dates and exact logical-byte totals |
| `voldiq_duplicate_candidates` | Metadata | Recorded equal-size groups of distinct file identities and paged member names |
| `voldiq_verify_duplicates` | Metadata and ReadContent | Matching content groups from selected file IDs in an authorized snapshot, verified against current local files |
| `voldiq_duplicate_analysis_start` | Metadata and ReadContent | Start an authorized snapshot folder analysis and return its job ID |
| `voldiq_duplicate_analysis_results` | Metadata and ReadContent | Page a completed job's groups or the member IDs of one group |
| `voldiq_cleanup_candidates` | Metadata | Ranked, paged candidates for a supported built-in rule with recorded and current protection evidence |
| `voldiq_empty_folders` | Metadata | Paged indexed candidates whose current directory identity and membership could be checked |
| `voldiq_libraries` | Metadata and ReadContent | Recorded game or media evidence and logical sizes from an authorized snapshot and indexed folder |
| `voldiq_export_csv` | Metadata + Export | Bounded files/folders CSV page and scope/filter/coverage metadata; full paths require explicit opt-in |
| `voldiq_query_translate` | Metadata | Offline expression proposal and exact unparsed input spans; no snapshot/query execution |
| `voldiq_details` | Metadata | One indexed entry, path, ancestor metadata and original snapshot observation when recorded |
| `voldiq_folder_metadata` | Metadata; ReadContent to include note text | Current protection status and optional plain-text note for the exact indexed directory identity |
| `voldiq_folder_budget` | Metadata | Current native-identity limit, indexed logical usage, coverage, measured image-file equivalent and qualified limit forecast |
| `voldiq_history` | Metadata | Paged compatible snapshots, including desktop captures |
| `voldiq_calendar` | Metadata | Stored UTC modification cohorts or a bounded day page; unknown dates, outside-month records and coverage remain explicit |
| `voldiq_diary` | Metadata | Adjacent retained observations through an authorized anchor; baselines, qualified comparisons and opaque historical context IDs |
| `voldiq_compare` | Metadata | Recorded logical-size differences between two independently authorized compatible captures, with paged entries and coverage/accounting qualification |
| `voldiq_trend` | Metadata | Paged logical folder measurements and a qualified projection through an authorized snapshot |
| `voldiq_plan_prepare` | PreparePlans + Metadata | Immutable manifest from exact snapshot node IDs, freshly checked against disk |
| `voldiq_plan_prepare_offload` | PreparePlans + Metadata | Exact source files, verified destination identity and chosen original handling in an owned transfer draft |
| `voldiq_plan_prepare_restore` | PreparePlans + Metadata | Owned archived copies, verified destination evidence and collision handling in an exact restore draft |
| `voldiq_plan_get` | Metadata | Owned manifest, lifecycle state and bounded result summary |
| `voldiq_transfers` | Metadata | Paged recorded transfers and restores for the current connection and plan binding |
| `voldiq_transfer_files` | Metadata, plus ReadContent for optional hashes | Paged file phases, publication dates and recorded destination context |
| `voldiq_plan_validate` | PreparePlans + Metadata | Current evidence observation for an owned plan ID and exact manifest hash |
| `voldiq_plan_request_approval` | RequestApproval + Metadata | Records a pending request, then returns `needs_human_approval` |
| `voldiq_plan_audit` | Metadata | Owned events paged after a sequence number |
| `voldiq_plan_execute` | ExecuteApproved + Metadata | Queues the exact plan ID and manifest hash for the desktop; returns `dispatch: queued` or an existing state |
| `voldiq_plan_cancel` | ExecuteApproved + Metadata | Cancels an owned queued plan or requests a running worker to stop safely |

All calls authorize in the backend. A client name, root announcement or snapshot ID grants no permission. Query pages use `query.offset` and `query.limit`; `total` and `largest` refer only to the authorized indexed dataset. Unknown fields and unsupported sort names are rejected. `query.text` remains literal name search. Optional `query.expression` uses the bounded core parser below; it intersects with structured filters, parent/scope and pagination rather than replacing them. The same compiler builds all metadata predicates, and a borrowed compiled query retains its exact source query.

`voldiq_stats`, `voldiq_query` and `voldiq_details` accept optional `display_units` with a value of `binary` or `decimal`. They add a `display` object with the selected units and labeled sizes alongside exact bytes. Queries include the largest size and one display row per returned item, in page order. Details include display rows for the item and its returned ancestors. Display rows carry the indexed ID and use null when allocation is unknown. Responses omit `display` when the argument is absent.

Statistics, search and item details share the `analysis` object in both CLI and MCP. It identifies the saved snapshot and reports the original observation time, measured coverage, engine version and accounting version. Empty search pages still identify their source. Older snapshots without a recorded observation return `analysis.observation: null`.

`voldiq_space_account`, `voldiq_compare` and `voldiq_trend` also accept `display_units`. Space account labels eligible indexed measurements and returns null for unavailable values. Comparison labels deltas and changes in page order, identified by path ID. Its `relative_percent` is present independently of `display_units` and is null when coverage or accounting is unverified or the earlier size is zero. Trends label each point by snapshot ID and include forecast values when the source provides them. The labeled sizes accompany the exact byte fields and use the same authorized scope.

An expression combines terms with AND using whitespace. Double quotes group spaces and make a whole quoted term literal. Backslashes are literal, including immediately before a closing quote; no shell expansion or escape processing is performed. Property names, name/path text and glob matching are case insensitive using lowercase Unicode scalar sequences. Expression/text are each limited to 4096 UTF-8 bytes, extension to 128 bytes, and an expression to 64 terms. An empty expression adds no predicate.

| Condition | Meaning/example |
| --- | --- |
| `report` or `"final report"` | Name contains the term or phrase |
| `name:"report (final)"` | Explicit literal name substring |
| `glob:report*.bin` | Full basename glob; `*` is any sequence and `?` one lowercase Unicode scalar |
| `path:"C:\Users\Example\Archive"` | Substring of the indexed absolute native path, never an authorization root |
| `pathglob:*Archive*movie.mp4` | Full indexed path glob; `*` may cross separators and backslashes stay literal |
| `ext:bin`, `ext:none` | Final extension, or no extension on a metadata file; `ext:.none` means the literal extension `none` |
| `category:video`, `category:image`, `category:audio` | Metadata files with one of the documented filename extensions below; no content inspection |
| `size>=1.5GiB` | Indexed logical bytes; decimal KB/MB/GB and binary KiB/MiB/GiB are distinct |
| `modified>=2024-02-29` | UTC calendar-day boundary |
| `modified=2024-02-29T23:59:59Z` | Exact captured UTC second |
| `type:file`, `type:folder`, `type:link` | Metadata file/folder classification, or raw reparse record |
| `cloud:placeholder` | One of the same five observed cloud filters described below |

Size and modification conditions accept `=`, `!=`, `<`, `<=`, `>` and `>=`; a colon on those two properties means equality. Byte units are case insensitive, through EB/EiB, and decimal fractions allow at most nine places. Checked integer arithmetic preserves fractional byte thresholds without floating-point rounding. Values outside u64 byte range are rejected. Date-only equality spans that UTC day; `>day` starts at the next day, `<=day` ends before the next day, `<day` ends before its start and `>=day` includes its start. Exact timestamps compare one second. Dates must be valid Gregorian dates from 1970 through 9999, with `Z` and no offset or fraction for timestamps.

Unknown dates never satisfy a date condition, including `!=`. A reparse record without observed file length never satisfies a size predicate. An incomplete folder exposes a lower bound: only `>` or `>=` can match when its observed bytes already prove that condition; equality, inequality and upper-bound predicates do not claim a complete total. Confirmed placeholder files retain their observed advertised length despite unknown allocation. Path predicates do not match native paths that cannot be represented losslessly as text. These are metadata conditions, never content reads or permission grants.

Globs are limited to 256 source characters. Character classes, brace expansion, boolean operators/parentheses, unknown properties and unavailable app attribution are rejected. Quote literal names containing expression punctuation. General glob matching has a shared 100,000,000-step query budget and cooperative cancellation; common exact/prefix/suffix/substring patterns use direct string matching. Exceeding a work limit fails the complete query without returning a partial page. Syntax/work errors use `invalid_query` (CLI exit 2), a UTF-8 byte position and static guidance without echoing user values. Unavailable snapshots and revoked/missing capabilities retain the existing non-disclosing operation errors. Expressions use the same core in the desktop advanced editor, saved views, native query bridge, CLI and MCP. Policy binding remains pending; native editor acceptance remains manual.

The desktop's human-maintained saved-workspace catalogue also validates queries with this compiler. It retains filters and presentation plus a current-folder/analysis-root scope policy, without transient node IDs or pagination. Loading binds to the current analysis and retains normal query checks. Favorite folders retain full observed native identity, revalidate before an explicit scan and pin their ancestors through the existing scanner's lifetime. The bounded SQLite catalogue uses revision-checked transactions and operation exclusion for writes. These preferences, labels and paths grant no agent permission. No catalogue read/write, favorite-scan, provisioning or approval tool is added to CLI/MCP; agent access to user-authored saved views would need its own explicit content/scope policy. Existing agent query and plan authorization remains unchanged.

The catalogue accepts at most 100 views and 100 favorite folders, 128 UTF-8 bytes per display name, 16 KiB per serialized view specification and 32767 UTF-8 bytes per favorite path. Exceeding a bound fails the write without a partial record or dropped filter. Saved date controls retain exact UTC midnight values; numeric filters must round-trip through the desktop's safe integer range. Unsupported schema/record/presentation values fail explicitly instead of resetting or silently adapting a view.

Category matching uses case-insensitive final extensions on metadata files, excluding ordinary directories. Video includes mp4, mkv, mov, avi, webm, m4v, wmv, mpeg and mpg. Image includes jpg, jpeg, png, gif, webp, bmp, tif, tiff, heic, heif, avif and svg. Audio includes mp3, wav, flac, aac, ogg, m4a, opus, wma and aiff. These finite sets neither identify extensionless media nor certify file content or cloud availability.

`voldiq_query_translate` accepts only `{"source":"archivos mayores de 1 GiB"}`. The CLI equivalent is `voldiq-cli translate "archivos mayores de 1 GiB"`. Both require a current Metadata capability, rechecked before translation, and use the same pure core translator as the desktop. The response contains `expression`, `conditions` and `unparsed` spans with exact original `text` and UTF-8 `start`/exclusive `end` positions. It does not load an index, authorize a path, run a query or change any file. Review and edit the expression before a separately authorized query.

Rules support explicit Spanish/English file/folder/media nouns, greater/less/at-least/at-most sizes, modification dates/ranges, named/path-contains phrases, extension/extensionless and a few observed cloud classifications. Examples are `files at least 1.5GB`, `vídeos modificados entre 2024-02-29 y 2024-03-01`, `files named "Final report"` and `files path contains "C:\Archive"`. Decimal/binary units and UTC dates use the existing exact parser. Requests are limited to 4096 UTF-8 bytes and 128 words/quoted phrases; the generated expression retains the normal 64-condition limit. Quotes preserve literal values without shell escaping. Malformed supported values fail with static guidance. Unknown words, negation, OR, relative ages and unavailable app attribution remain explicit unparsed spans. For example, `vídeos antiguos` proposes `type:file category:video` and flags `antiguos`; it never invents a cutoff date. The desktop previews the proposal, requires explicit partial-interpretation acceptance when needed and then offers an editable draft with its ordinary separate syntax validation and Apply.

Desktop syntax inspection is a bounded pure compilation with a tagged valid/invalid response, independent of an index or result-query channel. It never authorizes a path or prepares an operation. Applying a draft separately checks its query/analysis context, then normal metadata requests retain their index and scope checks. Map matches use the same compiled evaluator and its work budget, projected onto at most 350 native targets. Own and descendant record counts remain separate to avoid summing overlapping groups. Current map scope intersects any query scope; counts cover all matching records rather than a paginated subset. Matching folders and unlisted remainders retain context in every representation, while search leaves byte areas unchanged. No parser or filesystem traversal runs in the frontend.

Supported sort values are `size` (logical bytes, default), `allocated` (known allocation), `name` and `modified`. Allocation ordering includes explicitly partial positive evidence and keeps wholly unknown allocation after measured zero. Callers must retain `allocation_known`; ordering does not turn partial evidence into a complete measurement. `min_size` and `largest` remain logical bytes for every sort. CLI JSON queries use the same contract.

Optional `query.cloud` accepts `placeholder`, `recall_required`, `no_recall_flag`, `not_placeholder` and `unknown`; null/omission leaves it unrestricted. Every entry returns its captured `cloud` classification. Known placeholders distinguish file/folder and recall/no-recall-flag observations. Unknown includes legacy snapshots, unsupported providers/tags and unavailable evidence. `not_placeholder` concerns the detected Windows Cloud Files placeholder representation, not remote synchronization or backup ownership. No flag absence or pin intent proves that content is fully local. The handle-only classifier excludes the EA/RECALL_ON_OPEN alias and uses unambiguous offline/data-access indicators; see [Microsoft's attribute definitions](https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants).

Metadata file queries and file-type totals include the observed logical length of confirmed placeholder files. Their serialized `kind` remains `link`, with incomplete coverage/allocation; this does not grant content access or make them cleanup candidates. `files_only` and `kind:file` describe metadata file classification, while `kind:link` retains the reparse-record view. Cloud folders remain untraversed with incomplete subtree coverage. Snapshot schema 6 preserves classifications; old records migrate to `unknown` and need another scan for observation. CLI and MCP use the same filters, scope checks and cancellation. GUI cloud controls use these same predicates, with a bounded core projection for map totals. Live provider acceptance remains pending.

Incoming protocol lines are bounded to 64 KiB, tool arguments to 16 KiB and structured responses to 512 KiB. The fixed tool catalogue fits one page. At most four tool workers execute concurrently; their permits remain held even if a request disconnects before its blocking worker finishes. Query pages respect the connection limit, at most 500 entries. The service caches one loaded index, never serializes the entire tree, and rejects snapshots whose exclusion coverage no longer satisfies the current policy.

Connections can query saved snapshots from the desktop or another connection only when the current native root identity and exclusion coverage satisfy their own policy. The service checks small scope metadata before loading the index. Broader captures are rejected as a whole, not silently filtered into misleading totals. A snapshot ID grants no authority. Jobs remain private to their initiating connection.

`voldiq_history` and CLI `history [offset] [limit]` return at most 100 authorized snapshots per page. Offsets count visible captures. One SQLite read view keeps multi-page selection consistent during concurrent captures. A request examines at most 10,000 metadata rows; `limited: true` explicitly marks incomplete discovery. `next_offset` refers only to a known next authorized page. Matching `root_key` values identify the same stored native root and exact exclusions; do not infer growth from captures with incompatible coverage. Current authorization requires that the native root identity can still be verified; disconnected or replaced roots fail closed.

History records identify their `tier` as `detailed` or `summary`. New captures include `indexed_depth`, `allocation_complete` and `exclusion_count`. Older detailed records can return null for these fields. Summary captures hold root totals and measurement provenance. Query, comparison and calendar reads require detailed captures and return `snapshot_details_unavailable` when an otherwise authorized capture is a summary.

Agent scan results persist in the existing compact snapshot database. Desktop scans, duplicate verification, cleanup, restoration and snapshot work now use the same core OS operation lease as headless scans. A native guard retains it until the worker exits, including after cancellation or local completion acknowledgement. The existing `scan.lock` filename is retained for compatibility with earlier scan clients; it is not approval proof. Durable job history retains at most 10,000 agent scan records. GUI job mirroring and automatic shared-index persistence remain pending. The job table is not the file-operation security audit ledger.

CLI commands are listed by `voldiq-cli --help`. JSON envelopes have `schema_version: 1`. Exit codes are 0 success, 2 invalid arguments, 3 missing/invalid credential, 4 unavailable/failed operation, 5 independent human approval required and 130 cancelled foreground scan or cancellable metadata read. CLI scans remain in the foreground; `--wait` is accepted explicitly. Initial job identity goes to stderr, final JSON to stdout. Ctrl+C requests cancellation and waits for the worker to finish. MCP reserves stdout entirely for the protocol.

CLI `folder <snapshot_id> <node_id> [--note]` and MCP `voldiq_folder_metadata` with `include_note` omitted or false never read note text. Their `not_requested` value does not mean an empty note. Requesting text requires `ReadContent`; the human-only connection screen grants it explicitly. Notes remain literal untrusted text and cannot grant permissions or approve work. Reads verify the current native directory against scan evidence, so replacement or missing legacy evidence requires a rescan. A returned note is current; `source_snapshot` identifies folder evidence rather than a historical note. See [folder metadata](FOLDER-METADATA.md).

## Registered application claims

CLI `applications <snapshot_id> [JSON request]` and MCP `voldiq_applications` with `snapshot_id` and optional `query` use the same core attribution as the desktop. Windows registration support is disclosed as `application_attribution_available` in capabilities. A request can select indexed directory `scope`, `sort` (`size`, `name` or `files`), `offset` up to 1024, `limit` from 1 through 100 and `filters`. Filters use the shared metadata query/expression compiler; their own parent, scope, pagination and sort overrides are unavailable. File predicates match indexed files, not application registration names. `app:"Google Chrome"`, `app-id:<64 hexadecimal characters>` and `app-category:installation|data|cache|logs|unknown` select recorded application claims. Names use case-insensitive substrings; IDs are exact. All application conditions must hold for the same claim on a file. Overlapping claims do not duplicate file rows. These fields also work in `voldiq_query` and CSV filters, combined with ordinary predicates and scope. Missing/unavailable recorded evidence is an error. Ancestor claims outside the snapshot require separate Metadata authorization, including generic file queries; current permissions are checked again before delivery. No registry fallback, content read or cleanup authority follows from a match.

Metadata permission and current snapshot root identity/exclusion coverage are required before reading captured application evidence. New agent scans record only installation/profile claims that pass native Metadata authorization when captured. Claims rooted inside an authorized snapshot use its stored route map; ancestor claims outside that index require separate current Metadata path authorization. Recorded claims do not expand filesystem scope. The result contains only matching application claims, capped by the connection's page size again after fresh authorization. It omits the desktop chart and global visited, missing, unbound and duplicate registration counters. `registration_sources` exposes source and enumeration-completion flags only; those flags do not establish attribution completeness. Follow `next_offset` using the same snapshot, scope, filters and sort.

`attribution` is `captured` for saved evidence. `indexed_at` dates the file measurement. `registrations_started_at` and `registrations_observed_at` describe the registration read saved with that capture. Historical queries use recorded evidence. Legacy snapshots and failed captures report that evidence is unavailable. Exact decimal-string logical bytes partition into exclusive claims, shared claims counted once across all apps, and unattributed files. Exclusions and incomplete measurements remain explicit. Category breakdowns retain exact exclusive and shared counts and bytes with contextual, supplied or ambiguous confidence.

Stable Chrome, Edge and Brave profiles contribute data and Default/Profile-number HTTP Cache. Chrome's root `chrome_debug.log` has its own category. Firefox's standard Windows installer registration binds the current user's Roaming profile to Data and the separate Local `cache2` subtree to Cache. Other Local Firefox content and conflicting claims are Unknown. Missing categories are absent. Chrome, Edge and Brave profile claims can be available when `InstallLocation` is missing. These measurements are scoped to supported locations and confer no cleanup authority. [Mozilla's Windows profile locations](https://support.mozilla.org/en-US/kb/profiles-where-firefox-stores-user-data)

CLI Ctrl+C and MCP cancellation signal the shared worker. Cancellation returns no partial page. Current capability, root and exclusion scope, and page-size limits are checked before delivery.

Example request: `{"scope":0,"sort":"size","limit":20,"filters":{"expression":"type:file size>1GiB"}}`. CLI/MCP return the existing `schema_version: 1` envelope. Native paths are not included in this page; indexed root IDs are context for separately authorized queries, never file-action authority.



## Cleanup candidates from saved analyses

Use menu option `9` in the console, `cleanup-candidates <snapshot_id> <rule> [JSON options]` at the shell or `voldiq_cleanup_candidates` with `snapshot_id`, `rule` and optional `options`. The command requires Metadata and an authorized snapshot. `scope` is an indexed directory ID. Follow `next_offset` with the same snapshot, rule, scope and weights. The connection's page limit applies.

| Rule | Evidence used |
| --- | --- |
| `old_files` | Complete ordinary files unchanged for at least 90 days at the time of the scan |
| `user_temp` | Complete ordinary `.tmp` and `.temp` files unchanged for seven days in the temporary directory used by Voldiq's process |
| `project_temp` | The same extensions and age under recognized build output with an indexed project manifest. Captured global cache and dependency exclusions apply |
| `browser_cache` | External Blockfile cache payloads unchanged for seven days in a supported Chrome or Edge profile under Windows Local AppData |

The backend intersects the chosen scope with the rule location using native directory identities. Protected files, reparse records and entries without verified local identity evidence are omitted. `recorded_at` is the snapshot's observation time in Unix seconds. An unavailable observation time or rule location has its own `availability` value and omits totals. `recorded_complete` and unverified counts describe evidence in the returned scope.

`logical_bytes` counts recorded file paths as exact decimal strings. An individual `recorded_allocation_charge_bytes` is null when the scan did not measure it. Hard-link aliases can have a zero recorded charge. Actual recoverable bytes and current file use require live verification. Each candidate carries a breakdown with coverage, weight and contribution for size, age, regeneration, duplication, provenance and recovery in that order. To override the default weights, provide all six values from 0 to 100 with at least one nonzero. Unobserved signals remain null. Planning and human approval are separate operations.

## Empty folders

Use Cleanup → Empty folders in the desktop app, menu `9` → `5` in the console, `empty-folders <snapshot_id> [JSON options]` in the shell or `voldiq_empty_folders` with `snapshot_id` and optional `options`. CLI and MCP require Metadata and a saved observation of an authorized folder. An indexed directory `scope` narrows the review. Follow `next_after` using `options.after` with the same snapshot and scope. A page can have further folders to check even when it contains no confirmed rows.

The rule starts with indexed directories that had no children in the scan. Windows pins each eligible directory and verifies its immediate entries, including names hidden by normal Explorer settings. Incomplete observations, excluded children, changed identities and blocked directories cannot become confirmed results. The `checked_at` timestamp is the end of this page's check. A directory can gain entries after that time. Paths in the response are relative to the selected scope and contain directory names only.

The rule is informational. It reports folder emptiness at the time of the check and omits recoverable byte estimates. The desktop can open the indexed folder in Explorer. CLI and MCP expose no folder mutation or cleanup-plan authority through this output.

## Duplicate candidates

Use `duplicate-candidates <snapshot_id> [JSON options]` in the CLI or pass `snapshot_id` and optional `options` to `voldiq_duplicate_candidates`. An indexed directory `scope` narrows the snapshot. Groups contain at least two distinct file identities and are ordered by descending logical size. A hard link counts once. Pass `logical_bytes` with the exact size of a group to page its members in snapshot order.

Sizes are decimal byte strings. `min_bytes` defaults to `"1"`. Keep the same scope, size and filters when following `next_offset`. The default page is 25, subject to the connection limit. If the folder exceeds 250,000 qualifying identities, choose a narrower folder or raise the minimum size. Protected entries, cloud placeholders and files without sufficient recorded evidence are omitted. `recorded_complete`, `files_without_evidence` and `unverified_branches` describe coverage. `recorded_size_only` denotes candidates from the scan. Content equality and reclaimable allocation remain unknown.

## Verify exact duplicates

Run `verify-duplicates <snapshot_id> <JSON node IDs>` or call `voldiq_verify_duplicates` with `snapshot_id` and `node_ids`. Select 2–64 distinct file IDs from the same snapshot. The connection's page limit also bounds the maximum number of groups that can fit in the selection. Use the candidate member pages or snapshot search to find IDs. The console lists group sizes and file IDs through Duplicate candidates, then accepts the selection through Verify exact duplicates.

Voldiq opens authorized native files without recalling cloud contents. It checks recorded file identity, change time and size before reading. It collapses hard links, groups equal logical sizes, samples matching candidates and streams complete BLAKE3 hashes when the sample covers only part of a file. Requests have a worst-case budget of 256 MiB including samples and complete reads. Cancel the CLI operation with Ctrl+C or cancel the MCP request. Stale, protected or inaccessible evidence ends the request without a partial result.

The reply gives an observation time, the measured read bytes, comparison counts and groups of matching node IDs. Hashes and raw contents stay local. Results describe the selected files at verification time. Cleanup still uses its explicit plan, approval and current file checks.

## Duplicate analysis jobs

Use `voldiq_duplicate_analysis_start` with `snapshot_id` and optional `options`. Set `scope` to a snapshot folder ID or omit it for the root. `min_bytes` is an exact decimal byte string that defaults to `"1"`. Poll `voldiq_job_get` with the returned `job_id`. The job's progress gives candidates, samples, full hashes and bytes read. Cancel an active job through `voldiq_job_cancel`.

In the CLI, `duplicate-analysis <snapshot_id> [JSON options]` prints the job ID to stderr and waits. Another process using the same valid connection can check it with `jobs <job_id>` or request `cancel <job_id>`. Use `duplicate-results <job_id> [JSON options]` or `voldiq_duplicate_analysis_results` when the job completes. Options `offset` and `limit` page the result. Set `group` to one of the returned group numbers to page its file IDs. The interactive menu offers both analysis and result browsing.

The job uses the recorded scope and opens current regular files through authorized native handles. It collapses hard links, samples equal-size candidates and streams full hashes for matching samples. Report rows identify bytes observed during the job. Snapshot coverage, unavailable files and unverified branches remain explicit. Jobs reaching 250,000 eligible identities or 32 GiB of reads can fail with `limit_reached` and no report. Cancelled and interrupted jobs publish no report. Voldiq retains the latest 12 completed reports and leaves the job state queryable after report expiry. Current credentials, grants and protections govern report access. A worker stopped by process exit is reconciled as interrupted without restarting the analysis.

## CSV export pages

Privacy: `include_paths` now opts into both native paths and filter text. Without it, nonempty `query.text`, `query.expression` and `query.extension` are JSON null in the response metadata, with `filter_text_included=false`. This prevents embedded paths or sensitive URLs in filter strings from bypassing path consent. Numeric/enum filters and empty strings remain explicit; matching uses the original request. Redacted metadata is not directly replayable as a query. The same policy applies to complete desktop CSV/XLSX scope records. Desktop file saving is human-only and is not an additional MCP endpoint.

CSV export requires both `Metadata` and the independently human-granted `Export` capability. In Settings, Agents and permissions, select Export indexed metadata as CSV when creating a connection, then review the native confirmation. The option defaults to off. Existing connections gain no permission automatically. A metadata-only client can still query authorized metadata but Voldiq's CSV export endpoint denies it. This permission controls the export operation, not what a client does with metadata already returned by other authorized queries.

CLI `voldiq-cli export <snapshot_id> '{"items":"files"}'` and MCP `voldiq_export_csv({"snapshot_id":123,"request":{"items":"files"}})` return CSV inside the normal versioned JSON envelope. `items` accepts `files` or `folders`; optional `query` uses the existing filters, ordering, offset and limit. Item class is set by `items`. Results respect the connection page limit, at most 500 rows, offset up to 10000 and 256 KiB CSV per page. Follow `next_offset` with the same capture/filters. No file is written. Full paths and the scope root are omitted unless `include_paths` is explicitly true.

Every name/path field is quoted, embedded quotes are doubled and the literal `text: ` prefix is preserved in the data. This protects the delivered cells from being interpreted as spreadsheet formulas, including cells containing separators or line breaks. It deliberately changes spreadsheet-facing text: remove exactly one prefix only when decoding as data, and preserve it in spreadsheet workflows. Unlike quote/apostrophe escaping alone, a literal word prefix is not an escape character to discard. [OWASP describes CSV formula risks and spreadsheet round-trip limitations](https://owasp.org/www-community/attacks/CSV_Injection). No protection is claimed after a consumer removes the prefix or changes parsing rules. Numeric fields contain exact decimal digits; import them as text to preserve very large integers in spreadsheets.

The envelope retains measurement date/accounting, incomplete scope, exclusion count, normalized query, units, row/filtered counts and continuation. Recorded allocation requires its separate `allocation_known` flag; blank modification dates are unknown. Confirmed cloud metadata files retain their serialized link kind and do not establish resident content. The service rechecks current authorization before returning and supports cooperative cancellation without partial pages. GUI file export, other formats and native spreadsheet import acceptance remain pending.

## Scoped space account

CLI `voldiq-cli space <snapshot_id>` and MCP `voldiq_space_account({"snapshot_id":123})` explain one authorized stored capture through the shared core. The result keeps exact decimal byte strings, observation date, coverage, exclusions, accounting status, known file allocation, logical path totals and cloud/reparse metadata. Missing evidence remains unavailable. Current accounting already assigns hardlink allocation once; logical path totals can count multiple names for the same file.

The service requires Metadata, checks the snapshot's native root identity and exclusion coverage, and repeats authorization before returning. A cached snapshot does not preserve revoked permission. The report always has `volume: {"kind":"scoped_only"}` and `residual: {"kind":"unavailable","reason":"scoped_only"}`. A folder grant does not authorize the containing volume's usage, free space, reserves or caller allowance. There is no whole-volume option and this adapter never invokes the native volume reader.

CLI Ctrl+C and MCP request cancellation use the existing cooperative worker lifetime. Initial snapshot loading may finish before observing cancellation; cancelled summaries return no partial report. Signal/notification delivery remains separate runtime acceptance. This call does not scan, read file contents, hydrate placeholders, request approval or modify files.

## Recorded library analysis

Run `voldiq-cli libraries <snapshot_id> games` or `voldiq-cli libraries <snapshot_id> media`. An optional JSON request accepts an indexed folder `scope`, an `offset` through 1024 and a `limit` from 1 through 100. The connection can further restrict page size. MCP `voldiq_libraries` takes `snapshot_id`, `kind` and optional `query` with the same fields.

Desktop snapshot saves record library evidence from the current scan. Agent scans record it when the connection has Scan, Metadata and ReadContent, with a content check for each bounded signature or manifest read. Querying a report requires Metadata, ReadContent and current authorization for the snapshot root and exclusions. Library rows and byte totals use the saved index and evidence within the requested folder. A game row requires both its manifest and install folder in that scope. `recorded_scan` identifies a snapshot without library evidence. `recorded: true` identifies an available report based on a saved capture.

## Snapshot comparison

CLI `compare <before_id> <after_id> [offset] [limit]` and MCP `voldiq_compare` with `before`, `after`, optional `offset` and `limit` call the same core comparison as the desktop. IDs must be positive and distinct, offset at most 10000 and limit from 1 through 200, default 50. Returned entries are also capped by the connection's page size. Totals cover the authorized pair, independently of the returned page; directory rollups are excluded from `file_changes` totals. Both snapshots must pass current native root identity and exclusion-coverage authorization, with directory guards held during the read and fresh authorization before returning. Neither an ID nor access to one capture grants access to the other. This path reads compact SQLite interval metadata without loading two indexes.

The pair must share a stored root, volume and exclusions. Known unsupported accounting revisions fail. Legacy unknown revisions return `accounting: unknown`; `coverage_complete` is separate and `reliable` requires both complete coverage and compatible accounting. Missing records under incomplete capture coverage remain newly observed/unobserved, rather than proof of addition/deletion. Results describe recorded logical path bytes, not reclaimed allocation or a claim about who modified a file. No comparison prepares, approves or executes an operation, reads notes, follows reparse points or hydrates content.

CLI Ctrl+C requests cancellation and waits for its read worker before returning exit 130. MCP cancellation notifications and dropped handlers signal the comparison's cooperative token; its worker permit remains held until it exits. Checkpoints run between rows, while a SQLite aggregate/count call may complete before observing cancellation. Cancelled reads return no partial comparison. Other tool cancellations retain their existing semantics, including explicit plan cancellation for file-operation requests. No new cancellation tool or approval bypass is exposed.

## Folder budget analysis

CLI `budget <snapshot_id> <node_id>` and MCP `voldiq_folder_budget` with those same two fields read the shared core report for an indexed directory. Both require current Metadata permission, native root/folder identity and compatible exclusion coverage; permission is rechecked before returning the report. The saved limit is current metadata, while `source_snapshot` and `observation` identify the usage evidence. Byte counts and limits are exact decimal strings. A missing budget is null, and incomplete/provisional totals remain lower bounds. These calls never read notes, hydrate placeholders or modify limits or files. Saving and removing limits are human GUI actions only, with a strict native identity pin, operation exclusion and optimistic revision checks.

Snapshot schema 7 adds `observation`: actual core completion time, completeness, engine version and accounting revision. Snapshot `captured` remains save time. Legacy records retain unknown observations; reopening or saving an index does not create a new measurement. Forecasts examine at most 30 measurement days using bounded metadata queries, matching native root/folder identity, exact exclusions and accounting revision. At least six distinct days spanning a week are required, with no gap over seven days. Incomplete, stale, incompatible, decreasing or highly variable history has an explicit unavailable reason. An estimate's low/high interval-rate range is a heuristic, not a statistical confidence interval or a volume-full date; its slow bound is limited to 366 days.

Image-file equivalents use at most 128 positive-size indexed image-extension matches ordered by name in that folder scope. The response discloses sample count, total matching count, mean logical bytes and approximate equivalent count. This metadata sample is not random or a content classifier, and the equivalent is unavailable for incomplete coverage or an empty sample. It never assumes a generic image size or claims content is locally resident.

## Plan review

Use `transfers` with an optional JSON object or call `voldiq_transfers` to list recorded transfers and restorations. Set `limit` from 1 to 25 and use the returned `next_before` plan ID as `before`. The backend applies the connection's page limit. Each summary gives the recorded state, file count, confirmed publication count and bytes, and the time of the recorded destination observation.

Use `transfer-files <JSON request>` or `voldiq_transfer_files` with `plan_id`, optional `after` and `limit`, and optional `include_hashes`. Continue from `next_after` until it is null. File rows include the recorded destination folder preview, output name, phase, verification bytes and dates, and any interruption timestamp. `include_hashes` defaults to false and requires ReadContent. Each result carries the exact manifest hash. The catalogue uses the connection's current credential and policy binding and can read matching records while a drive is disconnected. `currently_connected` is null because this read uses recorded observations. Restore preparation still requires a fresh authorized archive scan and separate human approval.

Use `plan prepare <snapshot_id> <JSON node IDs>` with file IDs returned by a query on that same snapshot. For example, the selection argument has the shape `[4,9]`. The backend requires complete regular files, persisted native identities and unchanged live evidence. A legacy snapshot without native evidence needs a rescan; it is never promoted to live authority. The manifest preserves the source snapshot flag and passes the same root, exclusion and protection checks.

`plan request <plan_id>` records the exact request and returns exit 5, `needs_human_approval`. This is an accepted request awaiting a human, not an approval or file operation. MCP returns that same code as a structured tool error. Use `plan get <plan_id>` or `voldiq_plan_get` for subsequent state. `plan audit <plan_id> [after_sequence] [limit]` reads bounded lifecycle events.

Use `plan validate <plan_id> <manifest_hash>` or `voldiq_plan_validate` with `plan_id` and `manifest_hash` for a read-only observation before requesting approval. `status` is `matches`, `evidence_unavailable`, `unsupported` or `closed`. Evidence that differs or cannot be verified is `evidence_unavailable`. A closed result includes the observed lifecycle `state`, including `expired` or `executing`. `checked_at` is a UTC Unix timestamp in seconds. The result contains only these three fields. Use the ordinary human approval flow after a match. Dispatch still checks the exact selection under its own authority.

Cleanup → Agent plans lists 25 requests per page with connection identity, exact paths and file identities, byte strings, source scope, manifest hash and expiry. Check evidence displays the read-only observation for the selected plan. Approval requires a separate native Yes/No dialog and revalidation after it. Rejection revokes the live grant. Closing the window ends the review session and discards its grants, including while a confirmation is pending. A later session requires renewed approval. Human review does not change the connection's last-agent-use time.

Approval lasts at most two minutes and is bound to one exact manifest, credential, policy and user. The public manifest is at most 440 KiB, leaving room for the bounded result and envelope. Transfer and restore proposals also use the independent approval flow described above. See [the core boundary](AGENT-PLANS.md).

Execution permission is a separate human provisioning option, off by default. CLI `plan execute <plan_id> <manifest_hash>` and MCP `voldiq_plan_execute` queue an exact request. The desktop worker owns the live human authority, shared operation lease, journal and native helper. Headless processes never launch a helper. Without an observed independent approval session, a fresh request returns `needs_human_approval`; the availability probe is not approval proof. A closing session can invalidate a queued request before the worker acts. Poll `plan get` for actual state and bounded per-node outcomes. Repeating a request reports existing execution or terminal state rather than repeating I/O.

CLI `plan cancel <plan_id> <manifest_hash>` and MCP `voldiq_plan_cancel` can stop an owned queued plan or request safe cancellation during execution. A running plan stays `executing` until the worker records its result. Do not interpret a cancellation request as proof that nothing moved or everything returned. Unknown and partial outcomes remain explicit. The native review screen also offers a stop request and recorded outcome counts. Native interaction and elevated/Shell acceptance remain manual.

Jobs belong to the process doing the work, independently of a particular tool request. If a client kills its stdio server, the OS releases the lease. A job-status query reconciles that owner's unfinished records as interrupted when it can acquire the free lease; a new agent scan also reconciles stale records before starting. A busy lease never proves interruption. There is no resident daemon and no automatic retry. SQLite transactions preserve committed snapshots. Cooperative cancellation cannot interrupt a blocked operating-system call.

## Boundaries

Metadata and explicitly permitted note content stay local until the client receives them. An AI client may send them to its provider. Stdio is a transport, not a promise that nothing leaves the device.

These checks control operations through Voldiq. They do not sandbox an agent that independently has filesystem access under the same Windows account. Local SQLite state and hashes are not claimed tamper-proof against such a process. No tool treats file names, notes or other indexed text as instructions.

The tools table is checked against the catalogue returned by the Windows executable to the official SDK client. The retained CLI and SDK fixtures exercise scoped reads, exact-hash execution and cancellation requests, absent human approval, rejected approval injection and replay. The core dispatch fixture covers independent approval, helper refusal, the persisted result and a closed review session.

The verification client was configured and connected with temporary credentials and disposable files. Native provisioning, review, event presentation and the full elevated Shell route still need manual acceptance. User clients still need their own configuration and connection.

## Authorized volumes

Use CLI `volumes [offset] [limit]` or MCP `voldiq_volumes` with optional `offset` and `limit`. The default page size is 32, capped by the connection policy. `next_offset` is null on the last page. `supported` identifies Windows support. An empty Windows page means the connection has no matching whole-volume grants. The request accepts paging only. Each reported root comes from the current connection policy.

The grant must resolve to the native volume root using a pinned directory handle and current identity. An exclusion within the grant or on the same volume suppresses its aggregate readings. The host drive list and other mount aliases stay outside the response. The backend rechecks the eligible roots and the connection policy before returning. [Windows volume names](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-volume) · [Final path by handle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew)

Space counters use exact decimal byte strings and distinguish whole-volume totals from available space and quotas for the caller. `space` reports measured counters or an unavailable reason and any available caller counters. The volume label and filesystem may be null. Cancellation discards the response. [Volume information by handle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew) · [Caller space and quotas](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdiskfreespaceexw)

## Folder trends and forecasts

Use CLI `trend <snapshot_id> [days] [offset] [limit]` or MCP `voldiq_trend` with `snapshot_id`, optional `days`, `offset` and `limit`. Choose 7, 30, 90 or 365 days. The default interval is 30 days. Each result uses the anchor's stored root, native identity and exclusion group. Save order determines which captures are eligible through the anchor. Within that group the newest distinct observation sets the end of the interval.

The core retains at most 240 distinct measurements. Points are ordered by measurement time and use decimal byte strings. `next_offset` pages that retained series and is null at the end. Keep the same anchor and interval between requests. The default page size is 50, capped by the connection's policy and a maximum of 100. Retention edits can change the available points between calls. `limited` indicates the retained-series cap. `missing_dates` reports omitted captures without a known observation date.

The forecast uses the full retained interval. It includes the projection time, a logical-byte estimate, an observed-rate range, sample count and confidence when the same desktop model finds adequate recent, compatible growth. Otherwise `forecast` is null. The response describes the authorized folder's logical usage. Volume capacity and free-space counters remain in the desktop volume view. Cancellation discards the partial response.

## Recorded calendar and diary reads

CLI `calendar <snapshot_id> <YYYY-MM> [day] [offset] [limit]` and MCP `voldiq_calendar` read the same stored metadata. A month request returns `kind: month` with `report`; adding a day returns `kind: day` with `page`. MCP requires `day` when `offset` or `limit` is present. UTC months span 1970–9999. Month reports retain at most 31 daily bins, plus unknown-date and outside-month totals. Day pages retain at most 100 entries, offset at most 10,000, further capped by the connection's page-size policy.

These are sums of recorded logical file-path sizes grouped by last modification date. They are not bytes written, unique physical allocation or evidence of file use. Directories are not summed again. Confirmed file-placeholder metadata participates without opening content or hydrating anything. Creation times are not recorded. Unknown dates stay separate; Unix timestamp zero is a known date. Capture save time, actual observation provenance, partial coverage and unknown accounting remain explicit; unsupported accounting fails the calendar read.

CLI `diary <snapshot_id> [offset] [limit]` and MCP `voldiq_diary` compare adjacent retained captures in the anchor's native root/identity/exclusion group, up to that anchor. Pages contain at most ten events (default five) and up to five ranked changes per comparison; connection page limits cap both lists. The first retained capture is a baseline, not proof that its files were created then. Retention gaps cannot reconstruct intermediate actions. Incompatible accounting has a distinct event state; legacy and incomplete comparisons retain their qualification. Causes and actors are not inferred.

Pairs involving a summary use an aggregate event. It reports the signed difference between the recorded logical totals with the coverage and accounting qualification. Incompatible revisions use their existing separate state. Aggregate events have no path changes or file context IDs.

Both reads authorize and pin the stored scope before querying compact history, then repeat current authorization before returning. They do not load or publish another full index. Returned `path_id` values identify stored comparison context, and never serve as native file-action IDs or permission. CLI Ctrl+C and MCP cancellation cooperatively stop these reads while retaining worker ownership until exit; an SQLite count/sort may finish before observing cancellation. No partial read is returned. Signal/notification delivery remains separate runtime acceptance. Native Calendar/Diary screens use these same core reads through independently cancellable query families. Their visual, keyboard/focus and Windows scaling acceptance remains manual.
