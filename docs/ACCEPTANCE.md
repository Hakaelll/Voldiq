# Product acceptance

Voldiq 0.1.0 implements the original [specification](reference/requirements.md). The user reported that all outstanding checks were complete and requested final delivery and a GitHub release. This closes user-owned manual acceptance; it is not a new machine-generated benchmark or a claim that deferred diagnostic scripts were executed.

## Storage workbench acceptance

This record follows the 20 verification classes in the [workbench requirements](reference/storage-workbench-requirements.txt). The [retained inventory](TESTING.md) identifies which fixtures still run. The [Windows integration receipt](../benchmarks/workbench-ntfs-pause-source.json) records nine routine cases and all six toolchain checks. Earlier receipts document separate fixtures and their original revisions.

| # | Acceptance class | Evidence and remaining scope |
|---|---|---|
| 1 | Accounting and unknowns | The history fixture covers hard links, placeholders, signed differences, quota, reserve, overflow and unknown allocation. The desktop space report keeps path, allocation and volume counters separate. [Space evidence](../benchmarks/workbench-space-account-source-20261103.json) · [Integrated NTFS fixture](../benchmarks/workbench-ntfs-capture-runtime.json) |
| 2 | Agreement across views | Retained source checks exercise shared scoped search, category and geometry inputs. Manual rendering and keyboard checks remain pending. [Coverage matrix](WORKBENCH-COVERAGE.md) |
| 3 | Shared search and filters | The same query parser governs custom rules, indexed file queries and plan preparation. Retained CLI and SDK fixtures exercise normal adapter calls and authorization. [Rule filters](../benchmarks/workbench-custom-rule-search-source.json) |
| 4 | Snapshots with different coverage | The retained history fixture exercises full and partial captures, bounded comparison, and unavailable deltas for incompatible observations. Manual interaction with the comparison is pending. [Historical comparison](../benchmarks/workbench-historical-change-source.json) |
| 5 | Exact duplicates and changing files | The retained Windows tests compare hashes and hard-link identity, and refuse execution after the verified keeper changes. [Retained inventory](TESTING.md) |
| 6 | Cloud placeholders with no hydration | Owned metadata fixtures exercise tags, recall flags, exclusion and incomplete accounting. Live provider and native cloud-state acceptance remain pending. [Cloud metadata](../benchmarks/workbench-cloud-metadata-source-20261102.json) |
| 7 | Links and path escapes | The retained authorization case checks outside-scope sibling paths, native identities, excluded descendants and replaced roots. The earlier preflight fixtures separately exercise Windows path shapes. [Preflight](../benchmarks/workbench-preflight-source-20261101.json) |
| 8 | Cleanup without approval | The retained CLI, SDK and desktop cases reject a missing or forged approval and verify authorized requests do not self-approve. [Retained inventory](TESTING.md) |
| 9 | Wrong, revoked or unscoped credential | The live SDK negotiation verifies real authenticated calls and revocation. The CLI and native cases check independently scoped policy and denial. [Retained inventory](TESTING.md) |
| 10 | Altered, expired or reused plan | Retained desktop replay and wrong-hash refusals can be traced to the dispatch case. Wider manifest, approval-expiry and lease evidence remains in the original coverage record. [Coverage matrix](WORKBENCH-COVERAGE.md) |
| 11 | Competing plan executions | Approval consumption and worker leasing have prior fixture evidence. Current elevated production concurrency acceptance is pending. [Coverage matrix](WORKBENCH-COVERAGE.md) |
| 12 | Cancellation and restart | The retained history flow reopens state and exercises Live and pause lifecycle. The execution fixture stops after a simulated journal failure and records partial outcomes. Native failure recovery on an external device is pending. [Testing](TESTING.md) |
| 13 | Copy or verification failure | An owned archive-copy fixture rejects an incorrect digest and keeps source bytes. A positive approved cross-volume operation remains pending. [Restore content](../benchmarks/workbench-restore-content-source-20261105.json) |
| 14 | Destination disconnect | Admission and changed-destination source checks exist. Physical removal during copy is pending on a disposable second volume. [Transfer admission](../benchmarks/workbench-transfer-admission-source.json) |
| 15 | Restore collisions | Owned fixture evidence checks collision planning, preservation and a new alternate destination in the reviewed manifest. Native interaction and positive cross-volume restore remain pending. [Restore conflicts](../benchmarks/workbench-restore-conflicts-source.json) |
| 16 | Insufficient protection capacity | Owned quota and retention fixtures check capability, reservation and preflight accounting. Device-specific protection capacity is pending. [Vault quota](../benchmarks/workbench-vault-quota-source.json) |
| 17 | Missing optional dependencies | Packaging verifies the default WebView2 bootstrapper and its separate runtime requirement. Optional provider and codec paths expose unavailable states. Clean-machine Windows installation and actual optional capability coverage remain pending. [Distribution](../benchmarks/distribution-ntfs-pause.json) |
| 18 | Hostile names in exports | Retained export flows verify report literal handling, safe publication and rejection of active SVG payloads. Additional consumer, font and native save-dialog coverage is pending. [PDF](../benchmarks/workbench-pdf-source-20261103.json) · [Testing](TESTING.md) |
| 19 | Headless operation | The production CLI runs authorized scans, snapshots, searches and CSV without driving the desktop renderer. The official SDK negotiates stdio. Paired timings are available for two synthetic sizes. [CLI workloads](../benchmarks/headless-cli-paired-workloads-20261129.json) |
| 20 | Keyboard and Windows scaling | Frontend source, ownership and static markup checks exist. The light and dark CSS passed 28 measured contrast pairs for labels, selection and focus indicators. [Source contrast results](../benchmarks/workbench-theme-contrast.json). Native keyboard, focus and layout at 1366×768 and 1920×1080 with 125% and 150% scaling remain pending. [Coverage matrix](WORKBENCH-COVERAGE.md) |

Run the repository source gate against its owned fixtures with `./scripts/verify_project.ps1`. Use the portable preview and a scratch folder for manual UI checks. Cross-volume and raw NTFS verification require disposable data and a separate test volume. Current provider and LAN verification require explicitly configured test accounts or paired machines. Use the [coverage matrix](WORKBENCH-COVERAGE.md) and [workbench status](WORKBENCH-STATUS.md) for the ongoing implementation record.

### Review the portable preview with disposable data

Use the portable workbench preview labeled with the build under review. Its sample captures belong to its own profile. Keep any new scans and cleanup previews inside a folder you created for this review.

1. In **History**, choose **Open** on the latest **Detailed** capture of **Sample project storage**. Confirm **Overview** shows the saved analysis, then open **Explorer** to inspect its files. Return to **History** and compare two detailed captures of the same folder. Move the divider and check that each side keeps its own date and map.
2. With the saved capture open, open **Overview**, then **Space & drive diagnostics**. In **Space account**, choose **Explain space**. Check **Files measured** and **Volume measured** separately. Where allocation is available, the allocation description must identify the saved snapshot. Select a file in **Explorer** and check the inspector for the original scan date.
3. Scan a new disposable folder containing a file you created. Select the file in Explorer and open **Inspect file**, then choose **Check file use**. If a cleanup rule already matches this same file, expand **Review priority** in **Cleanup** and run the check there too. Close the row during a check and confirm that reopening it has no old response and leaves the file checkbox unchanged. End at the review tray if you prepare a cleanup plan.
4. In **Settings**, switch **Appearance** from **Light** to **Dark** and back. Check the Windows title bar, sidebar, and charts. Use `Ctrl+K` to open **Commands**. Repeat keyboard navigation at 1366×768 and 1920×1080 with 125% and 150% scaling. Check for visible focus, clipped labels, and inaccessible controls. Restore your original display settings when done.

Record the build, display settings, outcome, and any reproducible problem against the corresponding acceptance row.

## Original 0.1.0 acceptance record

| # | Required outcome | Delivery evidence |
|---|---|---|
| 1 | Install and launch without development tools | Offline current-user NSIS installer; clean Windows checks accepted by the user. |
| 2 | Detect real drives | Native discovery of volumes, filesystems, capacity and accessibility; manual acceptance. |
| 3 | Scan a drive or folder | Real filesystem fixtures, directory scanning, NTFS integration and cancellation; manual acceptance. |
| 4 | Show measured storage usage | Distinct volume, logical and unique allocated sizes; aggregation and hard-link fixtures. |
| 5 | Navigate the treemap | Custom Canvas geometry, bounded descendant queries, pointer and keyboard navigation; manual acceptance. |
| 6 | Select folders and inspect details | Indexed paths, ancestors, direct children and cancellable details; manual acceptance. |
| 7 | Search files | Native filters, sorting, paging, keyboard navigation and Ctrl+K. |
| 8 | Find large files | Native file/folder rankings and scoped filters; manual acceptance. |
| 9 | Detect real duplicates | Complete BLAKE3 verification, identity checks, hard-link handling, cancellation and persisted hash reuse. |
| 10 | Review cleanup candidates | Explicit selections, immutable native previews, supported rules, exclusions and bounded pages. |
| 11 | Execute permitted removal with confirmation | Recycling and recorded-item restoration enabled for delivery; separate typed permanent removal, retained-handle validation and durable outcomes. |
| 12 | Cancel long operations | Scan, query, duplicate, cleanup and History cancellation; operation ownership rejects stale results. |
| 13 | Recover from access errors | Partial coverage, reported issues and error boundaries; manual acceptance. |
| 14 | Save and compare snapshots | Local SQLite persistence, reopened comparisons, growth and file changes; manual acceptance. |
| 15 | Remain usable during analysis | Filesystem work outside the UI thread, bounded results and concurrent live-index fixtures; manual acceptance. |
| 16 | Work offline | Local services and embedded offline WebView2 installer; manual acceptance. |
| 17 | Use Voldiq artwork | Supplied wordmark and application, installer and uninstaller icons. |
| 18 | Main tests pass | Final [six-stage source verification](../benchmarks/project-verification-release-010.json), retaining eight tests. |
| 19 | Produce a distribution build | Final [production distribution verification](../benchmarks/distribution-release-010.json) and [GitHub release](https://github.com/Hakaelll/Voldiq/releases/tag/v0.1.0). |
| 20 | Reproducible documentation and benchmarks | Architecture, security, testing, performance, subsystem references and archived measurements. |

## Evidence boundaries

Manual acceptance is the user's report. The final automation verifies source checks, native production assets and packaging. It does not invent measured frame rates, hardware-independent performance guarantees or a clean-machine report with environment details.

The earlier combined privileged recycling diagnostic was deferred and was not rerun during finalization. Its historical records retain that fact. Final activation follows the user's acceptance and instruction to finish delivery; it does not weaken runtime path, identity, confirmation, cancellation or no-overwrite checks.

The older windowless-process incident remains in the diagnostic history with no established root cause. Later normal exits and final manual acceptance do not retrospectively diagnose that instance. In-use images are never force-deleted as cache cleanup.

Performance targets remain hardware-dependent engineering targets. Recorded workloads, limitations and the withdrawn development-protocol observation are documented in [Performance](PERFORMANCE.md). Unsupported tool configurations, browser cache formats and filesystem behavior remain documented subsystem limits, rather than claims of universal support.

## Verification references

- [Testing and the retained eight-test inventory](TESTING.md)
- [Cleanup guarantees and experiments](CLEANUP.md)
- [Recycling transaction evidence](RECYCLE-TRANSACTION.md)
- [Windows packaging and release](DISTRIBUTION.md)
- [Original requirements](reference/requirements.md)
