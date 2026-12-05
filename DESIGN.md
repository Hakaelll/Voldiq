---
name: Voldiq
description: Compact Windows storage analysis with measured data in light and dark workspaces.
colors:
  accent: "#484a9e"
  accent-fill: "#484a9e"
  selected: "#eeedff"
  canvas: "#ffffff"
  surface: "#f8f8fa"
  paper: "#efeff4"
  border: "#e0e0e6"
  strong: "#83828b"
  text: "#141414"
  secondary: "#555460"
  muted: "#625f6c"
  action-fill: "#acafff"
  action-hover: "#9d9ff3"
  action-border: "#7678c8"
  action-text: "#191936"
  map-surface: "#f3f3f8"
  dark-map-surface: "#16191e"
  error: "#a32424"
  dark-canvas: "#101010"
  dark-surface: "#171719"
  dark-paper: "#222226"
  dark-border: "#343437"
  dark-strong: "#85858e"
  dark-text: "#fffdf9"
  dark-secondary: "#c5c5cc"
  dark-muted: "#a7abb7"
  dark-accent: "#b9c6f2"
  dark-accent-fill: "#45547c"
  dark-selected: "#292a33"
  dark-action-fill: "#171719"
  dark-action-hover: "#29292d"
  dark-action-border: "#96949a"
  dark-action-text: "#fffdf9"
  dark-error: "#f29797"
  map-blue: "#3272d1"
  map-violet: "#7a63c6"
  map-teal: "#219b8c"
  map-orange: "#e36a4a"
  map-ochre: "#e8aa35"
  map-pink: "#b76ac5"
  map-cyan: "#4aa3d5"
  map-slate: "#8a96a8"
  map-unknown: "#616e81"
typography:
  headline:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "28px"
    fontWeight: 500
    lineHeight: 1.25
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "17px"
    fontWeight: 600
    lineHeight: 1.4
  body:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.6
  data:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 400
  metadata:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "11px"
    fontWeight: 400
  metric:
    fontFamily: "Segoe UI Variable, Segoe UI, sans-serif"
    fontSize: "23px"
    fontWeight: 600
    letterSpacing: "-0.02em"
rounded:
  radius: "6px"
  inset: "3px"
  dialog: "14px"
  light-navigation: "999px"
  dark-navigation: "5px"
spacing:
  tight: "4px"
  small: "8px"
  control-gap: "10px"
  medium: "12px"
  panel-gap: "16px"
  panel-inset: "18px"
  compact-page: "20px"
  section-gap: "22px"
  page: "26px"
components:
  button-primary:
    backgroundColor: "{colors.action-fill}"
    textColor: "{colors.action-text}"
    rounded: "{rounded.radius}"
    padding: "6px 10px"
    height: "32px"
  button-primary-hover:
    backgroundColor: "{colors.action-hover}"
    textColor: "{colors.action-text}"
  button-secondary:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.text}"
    rounded: "{rounded.radius}"
    padding: "6px 10px"
    height: "32px"
  search:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.text}"
    rounded: "{rounded.radius}"
    padding: "9px 10px"
    width: "390px"
  navigation-active:
    backgroundColor: "{colors.selected}"
    textColor: "{colors.accent}"
    rounded: "{rounded.radius}"
    padding: "10px 12px"
  panel:
    backgroundColor: "{colors.canvas}"
    rounded: "{rounded.radius}"
  field:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.text}"
    rounded: "{rounded.radius}"
    padding: "7px 9px"
  file-row:
    typography: "{typography.label}"
    padding: "0 16px"
    height: "36px"
  notice:
    backgroundColor: "{colors.surface}"
    typography: "{typography.label}"
    rounded: "{rounded.radius}"
    padding: "10px 12px"
  history-controls:
    typography: "{typography.label}"
  history-row:
    typography: "{typography.body}"
    padding: "12px 16px"
    height: "68px"
---

# Design System: Voldiq

## Terminal console

The terminal mark follows the original Voldiq icon. Three filled disks have bright rims and recessed seams. The elevated angle gives the top face room for its oval hub and two radial lines around the blue sector. A crossed ASCII texture separates the sector in monochrome. The whole tilted piece revolves around the vertical axis under a fixed light while the Windows home prompt is idle. One revolution takes 14 seconds. Input and changes to the visible console area stop the animation. The Windows animation preference and the console's static option show the settled view.

The home menu stays beside the logo on a standard 80-column terminal. Its right column holds the wordmark, analysis and browsing actions, shortcuts, access instructions and input prompt. Only the logo moves. Narrow terminals stack the logo and menu when the columns cannot fit. Accented key markers identify actions. Section headings and aligned result rows keep attention on measured sizes. Filled ASCII bars show measured volume use or search result size relative to the largest match. Missing measurements use a dashed bar and an explicit unknown label. The console remains legible with color disabled.

### Custom cleanup rules and package context

Cleanup puts Custom rules beside Candidates. A compact list names saved rules and their folders. The active rule shows its revision and criteria above the matches. Creating a rule binds the current Explorer folder. Editing retains the saved binding. The form and a removal confirmation share the rule pane. Matches use a flat list with separate logical and allocated size labels, an evidence disclosure and an explicit selection for the common tray. The rule list stacks on narrower windows and the evidence uses the existing review weights.

The optional search filter occupies one line below the rule's existing criteria. Its saved expression appears with the revision above the results. Editing uses the normal rule form, and parser errors retain the draft for correction.

Developer Storage shows package context inside dependency rows. An evidence disclosure names the observed layout and date when available. Possible remnants have incomplete-use and recovery evidence and remain informational. These rows retain the existing method for opening the indexed folder in Explorer.

The cleanup candidate menu opens a saved analysis by snapshot and rule. Results align recorded file sizes, IDs and priority scores. The summary states when the evidence is partial or the rule location is unavailable. Recoverable space requires live verification.

Cleanup's Empty folders section presents a flat list of confirmed directories and a date for the current page. The list shows paths relative to the scan and opens each folder in Explorer. Partial coverage and pages with more folders to check stay visible even when the current page is empty.

The Duplicate candidates action lists byte-size groups or the file IDs and names for an exact size. Verify exact duplicates accepts those IDs and shows groups confirmed by a content check. Empty verification results name the selected scope. A changed or unavailable entry leaves the request without a verification result.

The console starts a folder analysis from a snapshot and shows its job ID. Duplicate analysis results opens the job's verified groups or the file IDs in a group. Partial evidence and additional pages have explicit labels.

## Light and dark workspaces

Vivid+Co informs the dark workspace. Obsidian and ivory set the large surfaces and foreground. Dark controls use thin outlines, short radii and restrained violet-blue focus accents. The strong colors belong to data.

Amra informs the light workspace. White and graphite keep text and shared surfaces clear. Periwinkle identifies the primary action and softly highlights selection. Rounded navigation and chart selectors keep a compact footprint. The measured drive and file-type rings use a slight violet tint inside their existing data marks.

Both themes use the supplied Voldiq mark and the Windows system font. Settings opens with Appearance and shows a swatch for each radio choice. The native Windows title bar follows the selected theme, including the preference restored when the desktop opens. The sidebar's dimensions, collapse behavior and Settings entry remain shared. Primary controls have a short press transition. The initial drive reading uses a 220 ms opacity reveal. Both Windows and Voldiq reduced-motion settings suppress these effects. The command palette and chart selector respond as soon as the user acts.

## Desktop interface references

### Shell and navigation

- Group destinations by the task they serve. Give the current section a clear marker and distinguish the selected drive and folder from actions on the current view. [Linear design refresh](https://linear.app/now/behind-the-latest-design-refresh) · [Things for Mac](https://culturedcode.com/things/) · [Files for Windows](https://files.community/)
- Give the chart or results most of the workspace. Put details and actions for the current selection in the inspector. Keep the inspector independently collapsible. [Nova workspace](https://help.nova.app/projects/workspace/) · [Sketch interface](https://www.sketch.com/docs/interface-and-settings/the-mac-app-interface/)
- TreeMap's dashboard, map, application analysis and historical comparisons inform Voldiq's desktop composition. An inset rail establishes the persistent navigation. Broad analytical surfaces group a chart with its controls or selected details. Rankings, legends and changes use compact rows inside each group. The rail, surfaces and accents follow Voldiq's light and dark themes. [TreeMap desktop views](https://github.com/Prithvi-Web/TreeMap-Disk-Visualizer#readme)

### Storage and trends

- Let the drive measurement anchor Overview beside the scan action. In Explorer, give the map the available height and keep paths, sizes, and view switching close to it. Use flat, aligned rankings when exact values carry more information than another chart. [DaisyDisk disk overview](https://web.daisydiskapp.com/guide/4/en/DisksOverview/) · [DaisyDisk map](https://daisydiskapp.com/guide/4/en/UnderstandingSunburst) · [TreeMap Disk Visualizer](https://github.com/Prithvi-Web/TreeMap-Disk-Visualizer#readme) · [TreeSize visual tour](https://www.jam-software.com/treesize/screens.shtml) · [GrandPerspective](https://grandperspectiv.sourceforge.net/)
- Use a legible time axis, visible units and a row of recorded changes beneath the chart. Use the same category colors between a plot and its legend. [Grafana time series](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/time-series/) · [Vercel Query](https://vercel.com/docs/query)

### Commands and evidence

- Keep commands in a single left-aligned list below the input. Show the keyboard selection and shortcut alongside the command. Put selection-specific actions in the detail context. [Raycast Search Bar](https://manual.raycast.com/search-bar) · [PowerToys Command Palette](https://learn.microsoft.com/en-us/windows/powertoys/command-palette/overview)
- Keep active filters above the results and make the current scope legible. Show what a review row represents and open the underlying evidence within its context. [Tailscale device filters](https://tailscale.com/docs/features/access-control/device-management/how-to/filter) · [Sentry issue details](https://sentry.io/changelog/new-issue-details-ui-now-available/)

## Overview

The unscanned Overview leads with the drive scan and folder picker, followed by up to three recent paths. A divider separates scanning from the selected drive. The measured ring sits beside used, free and capacity values where the panel has room, with the observation below. The two sections stack below 850px in the same reading order. Missing measurements stay unavailable and scanning starts on request.

The indexed summary pairs the selected folder’s logical size and counts with the measurement date and relative age. A disclosure explains coverage and exposes the recorded engine version, accounting revision and configured exclusions where available. A saved snapshot shows its save date separately and provisional scans identify their status. Whole-volume counters keep their own observation.

Largest items offers Files and Folders in the existing text section controls. Each list shows up to ten items across the indexed scope, with bars proportional to the largest item in that list. An item's path distinguishes identical names. A plain activation opens the file’s parent and inspector or the indexed folder in Explorer. Modifier selection remains available. Browse ranking opens the existing searchable ranking for the chosen kind.

Storage cost is an optional Overview section. The dated tariff table aligns the current and scenario monthly charges. An explicit action can capture the indexed folder's logical size as a billing assumption. The editor opens inline and tariffs stay in the current Overview session.

Libraries shares the Overview section navigation. Games and Media use a flat list with the application and measured subcategories. Each Media row aligns its observed total with its name and shows the share of each measured category as a thin, labeled composition bar. Partial attribution shows an observed subtotal. The shared manual folder list reports separate indexed totals and explains potential overlap. Unknown media folders receive size information only.

The library list identifies recorded snapshot evidence near its measured totals. A snapshot without a capture offers the next step without inventing sizes.

Overview groups Drive health under Space & drive diagnostics. Check drive is explicit. The report pairs its checked time and scan root with a short row of device counters or the Windows access or support state for each mapped disk.

System storage sits beside Space account. Its explicit check presents a flat list of indexed Windows locations and host virtual disks. Each row identifies the location and its recorded logical size. Known allocation appears only where it can be attributed to the individual indexed file. Unobserved paths, unavailable locations and paths outside the scan have different labels. The panel links to Windows Storage settings and leaves the space account's residual calculation separate.

Existing paging records use the Windows registry path and the scan's size, with a separate coverage line. A custom Docker VHDX can be chosen through the native file picker. The selected disk appears as an explicit manual row, with a clear action and an outside-scope state that omits the path.

The Space account explains where to check a live file. In the file inspector, Check file use runs on request alongside the preview and download source actions. Reported applications appear in a compact list with their process IDs. Empty, incomplete and cancelled checks have distinct messages. The scope is one file name at the time of the check.

Overview, Cleanup, History and the Explorer list share text section controls with an underline for the active view. Explorer offers Map, List and Grid at this level. Map styles are chosen inside the map toolbar. The workspace toolbar shows drive and search controls on analysis views and the drive picker in Windows tools. Cleanup opens directly to candidates, with Recycle Bin and Windows Storage in Windows tools. History puts the measured trend before its snapshot rows and groups storage maintenance under Manage snapshots.

Cleanup ranks files under a single category picker. The table leads with each file's name, path and modification date, followed by aligned sizes and review priority. A priority opens its evidence beneath the file row. Weight controls stay inside a disclosure and reordering preserves explicit selections.

Built-in and custom rule rows use the same violet priority bar on a fixed 0–100 scale. The score and evidence coverage appear as text beside the bar, with separate labels for missing and below-one-percent weighted evidence. The bar keeps its scale across pages and weight changes. Opening the row reveals score contributions and an on-demand Windows file-use check. The file checkbox stays independent from the evidence controls.

Explorer places the path and coverage status next to the page title. The scan uses one compact status row. Idle Live, Folder budget and list filters use compact controls. Expand chart uses the same map surface with more vertical room and exits with Escape. The Treemap fits the available aspect ratio. Labels that fit within a tile use its own foreground color. Theme selection lives in Settings.

Chart types share a visible segmented radio group with a checked surface and visible keyboard focus. Export and Expand chart sit together at the far end. The lower row separates chart gestures from Map settings and Files. The Files disclosure contains List view, Grid view, map items and Inspector where available. Choosing an action collapses that disclosure. The arrangement follows the visual hierarchy of the [TreeMap map toolbar](https://github.com/Prithvi-Web/TreeMap-Disk-Visualizer/blob/main/src/ui/markup/015-view-treemap.html).

The Explorer map uses a compact heading that aligns the folder path, coverage and primary actions. An error-free completed scan moves into the heading with its measurement date. Active, partial and failed scans retain the progress and recovery row. List, Grid, Export chart and Expand chart sit with the segmented chart picker. Map settings and Map tools open as disclosures. At wider window sizes their content opens over the map and Escape returns focus to the disclosure. The layout gives remaining height to the chart and bounds the optional items list. Short windows and enlarged controls keep a scrolling fallback.

The live file inspector groups previews and download provenance under Inspect file. Reading starts with an explicit action. Text stays plain, thumbnails are static, and metadata remains visible when content is unsupported. Download provenance shows the recorded domain first. A separate button reveals the full URL as selectable text and closing the disclosure clears it.

Archive previews use a paged list of read-only names, entry kinds and declared file sizes. The inspector names any coverage limit and counts skipped records. Archive entries have no file actions or links.

Eligible local MP4 and MOV files offer a Compress video disclosure in the inspector. It explains the quality trade-off and opens native pickers for the encoder and new MP4. The same action becomes Cancel compression while work runs. The result compares original and copy sizes and gives the copy path for playback.

Populated maps show each sufficiently wide root region's percentage of the rendered measured weights, using the selected size metric. Nested children are excluded from this denominator to avoid counting the same bytes twice. The selection caption pairs its path and selected size with its indexed file count. File-type legends use responsive columns with aligned swatches and measured size/count labels.

The populated Overview uses independent columns. The left column groups measured drive usage, folder selection, indexed scope and operational readings. The right column stacks file types, largest items and the storage map. A populated summary places the existing folder picker next to its measured path. Capacity, scope, rankings and charts use the shared analytical surface. A ranking row pairs its file or folder name with its parent path and aligned size. The 112px measured volume ring stays separate from indexed logical size. File types use a donut and keyboard-accessible extension filters with bytes, file counts and percentages. Other retains the remainder. Each leading extension uses a distinct rank color shared with its legend. Total bytes and file counts also appear as accessible text. Space and drive diagnostics use a full-width disclosure below the primary analysis. At 1180px both columns become full-width. At 840px the summary and type legend stack within their sections.

Explorer rows now pair their logical sizes with compact bars scaled to the largest item in the complete filtered result, retaining the virtual row geometry. Folder details show a 48px composition strip for the five measured direct children and the parent remainder. Child colors match the actionable list below. The strip is omitted when child totals exceed the indexed parent size; it never fills missing measurements with sample values.

Explorer and Large files expose ordering on their Name, Logical size and Modified column headers. The active column uses stronger text, a directional chevron and `aria-sort`. Name is ascending, size and modification date descending. Header actions and the Sort selector share one typed query state; changing order resets the virtual list without changing its row geometry.

Developer storage uses a 44px measured category strip with bytes, percentages and directory counts below. Its category legends are filter buttons with pressed states; choosing a category twice or choosing All categories clears that filter. The legend and reset/order controls remain mounted through loading, while interaction is disabled. Category totals continue to describe the complete deduplicated result rather than the currently filtered page. Shared-store rows explain the indexed Cargo, pnpm or NuGet evidence in the existing item details. Largest first and Name are visible order controls. Narrow legends keep their measured values on one line when space permits. Zero-byte categories remain in the legend and have no bar segment.

Duplicate group rows include compact meters relative to the report's total potential allocation. The active group's copy-balance strip compares its unselected and selected copy counts across member pages. Each member identifies Keep or Selected for review, and selected rows use the shared selection surface. These are selection states, not deletion results or verified retained-file authority; the native review remains mandatory.

The exact duplicate progress strip describes sample comparison and full content verification separately. The completed summary identifies the group count as verified.

Duplicates has separate Exact copies and Similar images sections. Similar images explains the visual distance and the current folder scope above a ranked pair list. A selected pair opens two adjacent previews with shared zoom and independent scrolling. Each preview shows the path, oriented dimensions, logical size and recorded modification date. Checkboxes start empty and send the chosen files to the manual review tray. Visual distance grants no exact-duplicate authority.

History compares logical file changes with three bars on a shared signed scale around a central zero line. Added bytes extend right, removed bytes left, and Changed uses its complete signed net difference. Values and file counts remain readable beside each bar, including zero-byte changes. Newly observed and unobserved coverage stay separate and do not affect this scale. No extra chart runtime is loaded.

**Creative North Star: "The Windows storage workspace"**

Voldiq puts paths, file sizes and scan coverage in a compact desktop workspace. The built interface follows the user-selected white Windows direction and supplied Palantir, Linear and Dub references. Fine dividers organize the rail, toolbar and content without decorative elevation. Segoe UI keeps the controls consistent with Windows expectations.

The supplied stacked-storage logo is the identity asset. Its disc-shaped top and blue segment remain intact. Light mode is the default; dark mode changes the same semantic color roles. Both themes use the original raster through a centered 160% viewport crop in a bounded rounded frame, without added backing or padding.

**Key Characteristics:**

- A labeled 224px sidebar is the default. An explicit footer button switches to a 64px icon rail; the choice persists with existing appearance preferences. Hover and keyboard focus never resize the workspace.
- White content areas and fine neutral dividers support compact controls.
- Blue marks selection, focus and primary actions.
- Measured storage data determines chart area and totals.
- The original Voldiq logo remains visible in both themes.

This document records the initial built UI in `frontend/styles.css`, `frontend/App.svelte` and the component files. Finish approval covers the scored dark-logo matte and contrast corrections plus the initial browser empty and settings views. Populated native views, scan progress, IPC, the Canvas map, the virtual file list and access-issue dialog remain unassessed in a running Windows session. The mechanical detector reported no findings and the shipping raster provenance scanner reported zero missing entries; neither result proves those native workflows.

History extends this system with saved-snapshot controls and compact comparisons. Earlier desktop light, desktop dark and minimum-window dark screenshots showed its browser empty state. The subsequent loading, unavailable and deletion-focus changes were checked in source only. Saving, opening, deleting, compacting and comparing populated native snapshots remain unassessed.

## Colors

The palette uses white and neutral gray for structure, blue for interaction, and distinct category colors for the storage map. Frontmatter records exact source values. Each `dark-` token replaces its matching light role under the root dark-theme attribute.

### Primary

- **Selection blue** uses `accent` for current navigation, focus and carets; `selected` supplies the pale selection background.
- **Action blue** uses `accent-fill` behind primary button text. `accent-hover` is the actual shared hover value in both themes.

### Secondary

- **Measured map colors** share `frontend/lib/chart-colors.ts`. Type mode distinguishes folders (blue), images (gold), video (coral), audio (pink), code (teal), archives (violet), documents (cyan) and other files (slate). Remainder/unknown data stays neutral. Legacy ranked maps use the same eight-color palette. Size and age keep their existing logarithmic/date bands and use separate five-color ramps drawn from this single palette source; legends consume those exact ramps. Colors describe data categories or the selected metric, never cleanup permission or risk.

### Neutral

- **White canvas** uses `canvas` for ordinary controls. `panel` aliases canvas in light mode and surface in dark mode; `workspace` aliases surface in light mode and canvas in dark mode, separating the analysis panels from their background.
- **Quiet containers** use `surface` for the rail, empty state, notices and table headers. `paper` supports hover and inset backgrounds.
- **Fine structure** uses `border` for dividers and `strong` for fields, tooltips and dialog outlines.
- **Reading hierarchy** uses `text`, `secondary` and `muted` for primary content, explanation and metadata.
- **Error text** uses `error` within the same neutral notice container.

**The Semantic Theme Rule.** Use the existing semantic custom properties for new controls so theme changes update their text, background, border and focus together.

## Typography

The UI uses Segoe UI Variable with Segoe UI and sans-serif fallbacks. It has no separate display face. Canvas text uses Segoe UI explicitly. Use the frontmatter roles as the recorded hierarchy; paragraph body text has the body line height, while controls keep their native inherited line height.

Page headings use a compact 24px headline; panel and settings headings use title, paragraphs and controls use body, dense file rows use label, and footer annotations use metadata. Indexed logical size uses a 29px value. The welcome heading is 28px and the wordmark 23px (24px at the compact breakpoint). The existing Segoe family and numeric alignment remain authoritative.

**The Measured Number Rule.** Keep storage sizes and file counts aligned with tabular numerals. Right-align the file list's logical-size column; allow names and paths to wrap or truncate according to their container.

## Layout

The desktop shell reserves a stable 224px labeled sidebar or a manually selected 64px icon rail at every desktop breakpoint. The page list and drive summary scroll inside the rail. Settings and the collapse control stay visible in its footer. Theme controls live in Settings. The command palette opens from its sidebar button or Ctrl+K. The independent toolbar search searches the current analysis. The toolbar wraps within a 64px minimum height, with 24px desktop content insets. Settings labels stack at 840px.

Appearance places Binary (GiB) and Decimal (GB) in one labeled Storage units row. Charts, lists and size filters use the selected labels. Changing the unit preserves the byte threshold in a saved search.

The scan status row keeps pause, resume and cancel beside the current progress. Pausing means the engine is finishing the current read or metadata batch. Paused appears after the engine stops issuing reads. Withdraw pause keeps the operation running while the request is pending. Resume uses the same action position. Finishing identifies work after the scan has closed its pause controller.

Developer Storage identifies npm, pnpm and Yarn when the indexed install state supports a single manager. The detail panel groups the evidence rule version and marker date beneath the package-context explanation. Conflicting markers stay visibly unknown.

Overview has a collapsed Scan activity row. Its expanded list aligns the recorded path, origin, measured progress, state and available action. It refreshes while the panel is visible. Desktop scans use the main scan controls for cancellation. CLI and MCP rows can request cancellation in the list. Open snapshot loads a saved result as historical analysis. The list distinguishes a completed unsaved scan from a saved snapshot that has since become unavailable.

Agents and permissions labels the grant field Allowed locations and explains when whole-volume figures are available. Folder selection and the separate native confirmation use the existing form and controls.

History comparison and playback give the map a plot sized to the window height. Two inline radio options choose Size or File type. The size colors share the comparison or playback byte scale. Other contents keeps its own neutral swatch. Changing colors keeps the same area, scope and playback position. Animated exports use the colors and display units selected at submission.

History Trends puts the projected size, observed-rate range and measurement basis in one flat row beneath the folder plot. The leading value uses the forecast violet mixed with the theme's text color for readability. Its display units follow Appearance, and the exact byte value is available on the projected figure.

The populated Overview follows the hierarchy in `interface/01-overview-root.png` and `02-overview-folder.png`. The summary holds exact readings and rankings, and the wider column holds both visualizations. The capacity strip remains only in the unscanned Overview. Other data views use their shared header. The file list retains its 36px logical rows and bounded virtualization.

History uses a 12px control gap and 18px spacing below its toolbar. Snapshot rows have a 68px minimum height, medium vertical padding and panel-gap horizontal padding. Before and After selects wrap with a 180px minimum label width. Its recorded-size graphic is 110px high and uses the existing accent color.

History offers Save detailed and Save summary. Each row identifies its capture type and any partial coverage. A summary opens a flat reading panel with the recorded logical size as the largest figure and the indexed counts, coverage, measured time and saved time as labelled fields. The panel exposes Trends and Diary beside the root. Measurement details expand in place for depth, exclusions, allocation and engine evidence. Calendar, playback and comparison use detailed captures.

At 1100px and below, main padding becomes 20px and toolbar spacing tightens. The chosen sidebar width stays stable. At 840px the toolbar search occupies its own row and settings labels stack. Dashboard and welcome breakpoints are described above; long paths are bounded or wrapped, and totals retain explicit labels. Reduced-motion preferences continue to disable existing button transitions. Desktop resizing, Windows scaling and native focus remain manual acceptance checks.

**The One Rail Rule.** Expand labels within the existing navigation rail. Keep the workspace as the adjacent main area.

## Elevation & Depth

The built interface uses no box shadows. One-pixel borders and adjacent neutral backgrounds separate panels, fields and navigation. The access-issue dialog uses a fixed black backdrop at 25% opacity and a stronger border. Its depth comes from occlusion and the backdrop.

Buttons transition their background over the root motion duration of 140ms. Rail width uses the same duration with ease-out. The system reduced-motion preference and the saved Reduce motion setting suppress transitions and animations.

**The Border Depth Rule.** Use the existing border and background roles to organize content. Keep panel depth consistent with the flat built containers.

## Shapes

Controls, panels, notices and selection backgrounds use the radius token. Smaller chart insets and keyboard hints use the inset radius. The dialog uses the dialog radius. Table rows use square corners and bottom dividers.

Icons are inline outline SVGs, generally 18px, with a 24-unit viewbox, 1.6-unit current-color stroke and round caps and joins. The shared BrandMark crops the original 256px artwork identically in navigation and welcome states. Its frame follows the requested size without an added dark-theme circle or inset.

## Components

### Buttons

Primary actions use action blue and white text. Secondary controls use the canvas, text and border roles. Both use a minimum height of 32px, compact padding and an 8px icon gap. Hover changes the background; disabled controls use 50% opacity and a default cursor. Keyboard focus uses a 2px accent outline with a 2px offset.

### Inputs / Fields

Text fields, selects and textareas use a stronger neutral border and compact insets. The search control has one enclosing border, an outline icon and a keyboard hint. Focus belongs to the enclosing search container so its inner input does not draw a second ring. Settings controls retain native Windows select and checkbox behavior.

### Navigation

The rail groups Overview, Explorer and Large files at the top and Settings at the bottom. Active items use the selected background, accent text and semibold weight. Hover uses paper. Collapsed controls retain titles and accessible names. The same controls and SVG geometry serve both rail widths.

History adds a rail destination with the same current-page, icon and collapsed-label treatment.

### Cards / Containers

Panels have a fine border, canvas background and the standard control radius. Panel headings use compact insets with a title, optional explanation and optional action. The initial empty container centers the supplied logo, heading, paragraph and actions within a 430px minimum height. Its explanatory paragraph stops at 460px.

### Storage map and capacity

The populated summary aligns measured capacity and index figures in label/value rows, with a labelled capacity meter. The map sizes rectangles from actual logical or allocated bytes, with small gaps between regions. Selection uses an outline and hover exposes a neutral bordered tooltip. Map/List controls and a local metric selector retain real navigation and saved metric behavior. The Canvas implementation and its dark-theme appearance still need native populated review.

### File list

FileTable shows Name, Logical size, Modified and Type in aligned columns. Rows use fine bottom rules, a neutral hover background and a blue selected background. Names use outline icons and truncation; details show the full path. The selected item can be revealed in Windows Explorer or its path copied. List pagination, scrolling and keyboard behavior still need populated native verification.

### History

Save snapshot uses the existing primary button. Stored bytes and Compact align at the toolbar's opposite end. The status panel has a 240px minimum height. Loading shows "Loading…"; a failed history request shows "History unavailable" and Retry. Both use a polite live region, hide stored bytes and disable Compact. Only the ready state can show the history icon and "No snapshots yet". These states add no explanatory paragraph.

Snapshot rows show the root path, capture date, optional Partial label and right-aligned logical size. Paths truncate; dates use secondary metadata text. Open is a secondary action. Delete exposes inline Cancel and Delete snapshot controls, with the existing error color on the confirmation action. Before and After selects limit comparisons to compatible roots; Compare stays disabled for identical snapshots. Pagination uses the existing compact buttons.

Opening delete confirmation moves keyboard focus to Cancel. Cancelling restores focus to the row's delete trigger. A failed deletion keeps confirmation open and returns focus to Cancel. After successful deletion, focus moves to Save snapshot when enabled, otherwise to the Snapshot history region. This focus routing is recorded from source and remains unverified in native interaction.

Recorded size appears only when more than one compatible saved snapshot exists. The line uses actual logical-size values from the current snapshot page. Comparison rows show a path, an observation/change label and an aligned signed delta; partial coverage remains explicit. These populated states are documented from source, not native interaction verification.

### Developer storage

Projects and Git repositories share the local section navigation. Git uses a flat size table ordered by observed total. Partial coverage and unresolved stores appear beside the results. Repository paths open the matching indexed folder in Explorer.

Developer storage has a measured category bar and legend above a flat list/details split. The native Dependencies, Build and Cache totals cover all classified directories after nested candidates are excluded, before 50-row paging. No illustrative Other category is invented. The 340px detail column appears at 1200px and above; smaller windows stack it below the list. Selecting a row displays its indexed path, tool, sizes and file count. Open folder uses the existing guarded Explorer handler. Partial status sits outside the truncated path; unknown allocation stays Unknown. Docker remains mounted in the detail column through loading and paging, retains its independent read-only analysis and reports unknown/overlapping sizes. Its bars compare known category sizes with the largest known category, without implying additive totals. Loading, Retry and empty states keep short labels. List paging restores focus without moving it from Docker controls. Category filtering and alternate list ordering remain pending. Native visual acceptance belongs to the user.

### Manual selection preview

Cleanup uses compact icon-and-label buttons for User temporary files, Old files, Project temporary files and Browser HTTP cache. A filled selection surface and pressed state identify the active rule. It shows the existing age/extension criteria, candidate totals, native checkboxes and bounded pages. The user-temp rule offers Scan user temp; the other rules offer Rescan. Not indexed and Partial distinguish unavailable or incomplete coverage. Changing the rule clears selection. The selected-file workspace uses the surface tone instead of another vertical separator. Each selected file has a measured logical-byte share bar relative to the complete selection; empty files retain their names and sizes without a filled bar. All selections open the shared preview without another explanatory panel.

The user-requested Taste Skill source review informed this composition. Its marketing-page rules are adapted to the desktop task: the supplied palette, table separators and data graphics remain authoritative. The source linter flagged hairlines, the measured capacity ring and interaction shadows; those findings are not a visual score. No random marketing direction, photographs, decorative animation or automated browser inspection was introduced. Native visual acceptance remains manual.

Duplicate review uses the same preview and lists retained paths under Keep. Native checkboxes begin empty; group selection cannot consume its last copy. A compact Cancel action is available during fresh content verification. The advanced permanent action uses the same irreversible wording and typed DELETE confirmation as manual selections; the backend holds verified copies throughout removal.

File checkboxes share the name cell and appear only for complete regular files in a current scan. A compact footer reports selection count, Review selection and Clear. The native dialog presents full paths with wrapping, right-aligned Logical and Potential values and necessary hard-link labels. Close and Escape dismiss it. No files are preselected and no descriptive paragraph appears in the product. Compiler and source checks cover this addition; populated native visual acceptance remains with the user.

### Index management

Settings includes a Scan mode select with Automatic and Directory enumeration options. The saved choice applies to the next scan, and the control is disabled while an operation runs. The engine's measured method remains visible in existing progress rather than adding explanatory paragraphs to the form.

The Scanning group includes a compact Concurrency limit select with numeric values 1–8. It persists locally, defaults to 1 and is disabled during operations. No extra explanatory paragraph is added to the interface.

Settings adds an Index heading and Clear current analysis button. The action clears the loaded view after the native command succeeds and is disabled during operations or without a loaded path. It leaves saved history and local preferences intact. Engine errors use the existing notice rather than another confirmation dialog or explanatory panel.

### Search

The Search current analysis command opens the root Explorer search and moves focus to its field. Active analysis and cleanup or issue dialogs block the command palette. Typing a nonempty search in Overview opens Explorer results for the existing scope.

The Advanced button opens a compact nonmodal query editor below the toolbar. It uses the existing field, button, focus, border and surface tokens. A draft receives structured syntax inspection from the core after a short debounce; it does not replace applied results while typing. Syntax checked is distinct from permission or execution approval. Apply requires the exact validated draft, current query object and current analysis. Late replies, repeated text from an older request and context changes cannot enable it. Cancel/Escape leave the applied query intact and restore focus when the editor still owns it. Leaving indexed views or adopting another analysis dismisses the editor. Applied expressions remain visible in a compact bar with Clear expression.

Apply preserves the current map/list/grid representation, root, byte metric, color and inspection/cleanup-review sets. Other visible filters continue to intersect with the expression. Native syntax-error byte offsets become readable text positions. The bounded validation channel is separate from result queries; a pending syntax check cannot cancel the displayed list. No modal backdrop, new font, animation or decorative color is introduced.

Search highlighting in all five maps uses scoped core matches, including matching folder groups and entries beyond the drawn frontier. Matching a folder highlights its represented contents; tooltips explain that context. Exact remainder counts preserve matches outside loaded branches. Areas keep the selected byte metric and existing cloud projection. The footer distinguishes indexed matches from highlighted regions, and an item-list route covers matches without a drawable region. Loading and failure suppress stale highlights and expose status/retry rather than a zero-match claim. Native rendering, focus/keyboard and Windows scaling remain manual acceptance checks.

Describe a search is a collapsed native disclosure inside the Advanced editor. It reuses existing fields, buttons, Segoe UI, spacing and semantic colors. Interpret shows a local rule-based proposal, its condition count and the exact unparsed text. A partial interpretation requires the explicit Use only the interpreted conditions checkbox before Use as editable draft. The ordinary editable expression and syntax-checked Apply remain separate. No query runs from interpretation alone. Changing the description, draft, filters or analysis invalidates the proposal and its partial acceptance. Media categories describe filename extensions, not inspected content. Explicit UTC dates replace ambiguous relative ages; unknown intent remains visible.

### Saved workspaces and commands

Saved opens a compact two-column panel for named views and favorite folders. It saves all applied filters, page/representation, metric, depth, color and an explicit Current folder when loaded or Whole current analysis scope. It stores no transient analysis node IDs or list pagination. Load restores the view within the current analysis and keeps inspection and cleanup-review sets. Create, rename/change scope, replace and remove are distinct actions; secondary management controls stay under a disclosure. Errors expose Reload. Saving preferences is disabled while an operation owns the shared lease. A favorite identifies an observed local directory; Scan is an explicit new scan with native identity revalidation, using the existing scanner. Missing/replaced folders require choosing them again.

Commands and Ctrl+K open a 580px native dialog with one search field. Available actions, pages, charts, saved views and favorite folders appear in compact groups. Icon-led rows share a left edge. Folder paths and prerequisites sit beside the command label, or beneath it on narrow windows. Only the results region scrolls. Typing ranks available entries first, then label matches ahead of details and keywords. The selected row shows an accent edge and a return key hint. It tracks mouse movement and is kept in view when moving with arrow keys. Focus stays in search, Enter runs the highlighted command and Escape closes the dialog. Chart commands open the selected chart in the expanded Explorer. Close returns focus when still owned. Commands retain their ordinary index, operation and revision checks. The sidebar footer gives Settings the labeled slot beside the icon-only collapse control. Ctrl+, opens Settings from the workspace and the command palette.

The empty scan view places a short guide below the active scan controls. Skip tips dismisses it for the current profile. F1 and Help & shortcuts open a compact native dialog with guidance for the current screen. Explorer chart controls have their own shortcut rows when the chart is visible. Escape closes help and returns focus to its opener when possible.

### Windows updates

Settings shows Updates below Window. It uses the shared settings rows and buttons, and displays the installed version when updates are available. Check for updates queries GitHub Releases on demand. The row reports an available version, an up-to-date result or an actionable error. Download and review prepares the signed installer before a native confirmation names the exact version and explains that Voldiq will close. Cancellation returns to Settings. Unconfigured and non-installed builds show their availability without a download control.

Local network follows Updates as a compact Storage sharing disclosure. The host sees the exact fields being shared, an invitation countdown and a divided list of peers with individual revoke actions. Received measurements use the same labeled capacity bar and a timestamp. The join form opens on request, and its code stays obscured while pasting. Actions that remove a control return focus to the disclosure or the remaining heading.

Scan requests appear above the host's storage measurements so pending consent is visible first. The disclosure shows a request count when collapsed. A row names the paired device and drive and offers one approval button and one decline action. The receiving side polls only while its open panel has a pending request, and shows the latest admission status alongside the existing Refresh action.

### Storage trends

History → Trends uses the full workspace width. The scope and interval sit above a time-scaled logical-size chart, with a range control for the visible start date. A solid blue segment joins comparable observations. Gaps preserve partial coverage and accounting changes. A dashed violet extension marks a qualified projection and its text reports the observed-rate range and confidence. A separate signed change chart and measurement selector lead to the largest increases and decreases among immediate folders. Text labels and exact byte titles complement the chart colors. The projection covers this indexed scope. Native composition, keyboard interaction and Windows scaling remain manual.

The Trends toolbar switches between Folder size and Volume free space. The volume chart uses separate save-time measurements for the device recorded with the selected scope and has its own zoom. Changes in capacity break the line. A fill estimate uses a dashed extension to zero with a date range and a label that describes the stability of recent measured rates. The latest free bytes and measurement date stay visible when a forecast is unavailable.

Scheduled scans uses the existing Settings rows. A folder picker, cadence and exclusions define a capture. The list gives each schedule its folder, frequency and next due time or current state. A run history disclosure keeps outcomes and snapshot references available without expanding every schedule.

A schedule can set a growth alert in MiB. The schedule list shows the latest alert with its comparison date. The run history preserves individual alerts, and the live workspace notice opens the schedule section.

Scheduled scans includes an optional cleanup policy. The form reveals the query and limits only when review preparation is enabled. Each schedule shows its latest available review beside its regular actions. The existing cleanup dialog lists the exact paths and offers recycling after explicit confirmation. Run history shows unavailable, expired and invalidated reviews.

### Large-item filters

Large files adds an Items selector beside its existing filters, with Files and Folders choices. It defaults to Files, and Reset filters restores that choice. The same virtual list and details panel display folders without another explanatory paragraph or management action. Folder rows open their indexed scope through the existing navigation handler.

### Recent paths

The toolbar shows a 170px Recent selector only when completed scans have saved paths. The native select exposes full paths in its options and resets after an explicit choice, allowing the same path to be selected again. It is disabled during operations and in the browser preview. The existing wrapping toolbar contains it without widening the document. Settings provides a compact clear action. Stored routes do not introduce another navigation panel or explanatory paragraphs.

### Cleanup activity

Cleanup activity uses a flat divided surface, compact heading and semantic theme tokens. A fixed-layout table wraps full paths and result messages rather than widening the window; its 420px scrolling body contains up to 50 rows. File, Result and Started are the only column labels. Refresh returns to the latest page; Previous and Next preserve keyboard access by restoring focus to the region after loading. Unresolved and Unknown outcomes remain visibly unconfirmed. Saved rows provide no file actions. Native visual acceptance remains with the user.

### Notices and scan issues

Preview, incomplete coverage and engine errors appear as compact bordered messages. Scan progress exposes measured counts and cancellation state. The access-issue dialog has a constrained scrolling body and an explicit close action. The browser preview explains that real drive detection and scans require the Windows app, and disables those actions.

## Do's and Don'ts

### Do:

- Do use the semantic theme colors and the existing compact text hierarchy.
- Do preserve the supplied logo geometry and the shared centered crop in both themes.
- Do keep measured sizes, paths and incomplete coverage visible beside storage graphics.
- Do provide a list route for the Canvas map and visible keyboard focus on controls.
- Do honor both the saved motion preference and the system reduced-motion preference.
- Do keep History copy to action labels, recorded values and necessary coverage or empty-state messages.

### Don't:

- Don't invent populated charts or historical measurements for an empty scan.
- Don't change a map color into a semantic file-type promise without updating the implementation.
- Don't treat browser-only finish approval as verification of populated native or IPC workflows.
- Don't add another full sidebar when navigation labels can expand in the existing rail.

Independently generated file-type colors, virtual-list geometry and dialog accessibility behavior remain implementation details to assess in populated native views. The shared primary hover color is recorded as shipped, not as proof of complete dark-theme interaction review. No craft-floor defect was reported by the supplied mechanical scan; this record does not extend that result beyond its checked scope.

The treemap uses the reference's blue, navy, teal, orange, ochre and gray palette in both themes. Each fill has an explicit white or dark ink pair; the computed minimum contrast is 4.746:1. Labels and interaction outlines use the same paired ink. Selection requests a four-pixel stroke and hover two pixels, so their distinction also uses thickness. Strokes are clipped to each filled rectangle. These source-color calculations do not establish complete accessibility or native rendering acceptance.

The nine images in `interface/` are the user-pinned direction. Their sample data is illustrative and never shipped as measurements. The shared shell and both Overview compositions follow them. Explorer and Large files now share a flat list with a 300px details column above 1200px, stacked details below that width, and a viewport-filling virtual list. Their filters, selection, keyboard navigation and native actions remain connected. Details show measured sizes, date and item kind; folders retain file counts. Folder details show the five largest directly indexed children and their complete child count. Child buttons open indexed folders or select file details, retaining query cancellation and incomplete coverage labels. Large files adds indexed paths below names and size bars normalized to the largest item in the complete filtered result. That scale is computed before paging and stays stable across pages and sort choices. Native path construction is limited to the returned page and shares cancellation and the index read guard. Rows retain the existing 36px virtual geometry; populated visual acceptance remains manual. Cleanup now follows its rule-choice row, filename/path list and measured selection sidebar, stacking below 1200px. The sidebar preserves up to 500 selected rows across pages and resets with the rule or index revision. Review sends only IDs to the existing native validation; displayed logical totals are not reclaimable-byte promises. Recycle Bin uses an inline measured summary, and activity uses flat divided rows. Cleanup rows now show indexed modification dates, with unavailable timestamps kept explicit. Preview timestamps come from freshly verified filesystem metadata. The widened table remains inside its horizontal scrolling region. The header checkbox selects or clears only the displayed page, with an indeterminate state for partial selection. Other pages remain selected. The 500-file limit rejects an overflowing page atomically and leaves the accepted selection unchanged. Review remains explicit. Developer storage now has its measured category bar, list/details split and persistent Docker section; category filtering and size/name ordering apply before pagination. Category totals remain global while the list count follows its filter. Controls remain mounted during loading, and changing a filter resets its page and retry offset. History separates captures/trend and comparison into wide columns, stacking below 1200px, with actual entry counts and before/after sizes. Comparison category summaries now show complete regular-file totals rather than totals from the visible page. Added/Removed use logical bytes and file counts; Changed uses the signed net difference for regular files. Directory rollups are excluded. Partial newly observed/unobserved files stay separate from confirmed additions/deletions. History chart axes show whole-byte ticks and real capture dates, with measured time spacing, point markers and bounded size labels. Coincident timestamps share one position; flat series retain a finite scale. The responsive plot uses its actual width so chart text does not shrink with a fixed view box. Duplicates now uses a paged groups/files split with indexed representative names and member dates, explicit loading/retry and a bottom selection-review bar. Potential allocation remains an estimate; retained-copy authority stays in the verified cleanup preview. Settings now follows its divided form and visible theme choices. The map now draws a second level inside sufficiently large folder blocks. Overview returns at most 12 folder branches with eight logical-size-ranked direct children each, collected in one cancellable index pass with bounded retained candidates. Child weights follow the selected logical/allocated metric. Other is the measured parent remainder; inconsistent partial totals or small blocks retain the parent-only view. Hit testing chooses nested items before their enclosing folder, and opening a folder loads its own measured scope. Native rendering and whole-app performance acceptance remain manual. No browser or native visual automation was used.

The file-type summary displays eight ranked groups and a neutral Other segment. The 44px strip makes each named segment a filter button; segments with at least 12% of bytes also show their extension. Paired palette inks preserve label and keyboard-focus contrast in both themes. The persistent legend keeps tiny segments and zero-byte groups accessible. Segment weights use measured logical bytes; Other includes every remaining regular-file group, including groups omitted from the bounded native response. Its legend shows combined bytes and file count without offering an extension-filter action. Empty files contribute to counts but add no byte weight. Largest-item rows add a thin bar showing logical bytes relative to the indexed directory, using the same color as their map swatch. Selection retains its existing action and exposes its pressed state. Native presentation remains for manual acceptance.

History captures include a 16px comparison checkbox. A pair contains at most two captures with the same native root key; checkbox choices order them by capture time and stable ID. The existing Before/After controls remain available for explicit direction. Selecting or clearing captures invalidates pending comparison responses; Compare stays disabled until two distinct captures are chosen. Populated visual and keyboard acceptance remain manual.


Folder navigation in the map uses a finite 160 ms ease-out transition when a measured source or destination rectangle is visible. Pointer entry expands from that rectangle; returning to the parent contracts into it. The previous and current bounded layouts crossfade without bitmap capture. Keyboard navigation, ordinary data refreshes, metric changes, resizing, first render and movement-reduced settings stay immediate. Input interrupts outstanding frames before hit testing, and hidden or unmounted maps cancel their frame. Native presentation and frame-rate acceptance remain manual.

## Skyline, version 0.2.0

Skyline extends the existing storage explorer with a Canvas 2D architectural view. This section supersedes the earlier rank-colored nested-map description. Treemap and Skyline consume one byte-conserving frontier in fixed coordinates. File-category colors are amber, terracotta, olive, teal, violet and neutral; the default size colors progress from green through amber to red, and age uses its distinct dated bands. The default height is descendant modification age with explicit coverage, never last access. The small rooftop equipment and facade windows are deterministic decoration, clipped to their building and removed at small pixel sizes.

Storage representations use a compact segmented control, with camera controls on the viewport. The visual explorer keeps the heading, scan status and breadcrumb compact. The integrated rail collapses, and the 300px inspector becomes an overlay below 1200px. The paged file list remains available below the map or as a full view.

Skyline sits on a thin, neutral base that follows the map theme. Labels sit directly on roofs when the text fits the exposed surface. The selected or hovered roof keeps a bordered label with its name and size.

The canonical implementation is frontend/styles.css, frontend/components/StorageMap.svelte and frontend/lib/storage-map.ts. Technical details and evidence are documented in docs/SKYLINE.md; that file does not define a second visual system.

## Historical visual comparison

Compare snapshots expands to a full-width workspace while retaining the capture selectors and paged change details. Back to captures restores the selection area. Two historical treemaps use the existing layout and category palette with one byte-to-area scale. Neutral plot area is explicitly separate from volume free space. Labels retain each capture's save date and independently known measurement date. Recorded absolute and relative differences remain distinct from a claim of physical growth.

Recorded change colors both maps with the same meaning for growth, reduction, unchanged size and unavailable change. Tile area still shows each capture's recorded logical size. The legend, tile descriptions and ranked table explain the colors, and the table shows the signed value. A file can have a measured difference even when it fell below the tile limit on one side. The Other remainder has no per-entry change value.

The divider follows the [WAI-ARIA slider pattern](https://www.w3.org/WAI/ARIA/apg/patterns/slider/), with a named value, arrow steps, Home/End and larger Page Up/Down steps. Pointer capture keeps a drag attached to its handle. Root/Up, a paged union of recorded folders and a ranked-entry table provide coordinated navigation without turning persisted path IDs into file-action IDs. Each map retains at most 160 entries and an explicit remainder; the folder picker includes omitted and zero-byte folders in pages of 100. Loading and failure replace stale geometry, with reload and root recovery. No new animation, assets or visual tokens are introduced. Populated rendering, keyboard/focus, assistive technology, scaling and device performance remain manual acceptance.

## Folder budgets and measured estimates

The indexed workspace has one compact, expandable Folder budget panel above its main content. It follows the existing bordered panels, spacing, typography and theme tokens. Its summary shows logical path bytes, the saved limit, a bounded progress indicator and a written status. Partial or provisional coverage says At least; a proven excess remains visible without implying known remaining capacity. Limits belong to a verified native folder identity. Saving and removing a limit are explicit human actions with revision checks; historical views remain read-only.

Opening the panel requests its detailed analysis. Forecasts use distinct, compatible measurement days rather than snapshot save times. Unavailable, stale, partial, variable and non-growing histories have specific messages. An estimate shows a calendar date, an observed-rate range and its measurement basis; it does not predict volume free space. Image-file equivalents disclose the first bounded name-ordered sample of actual indexed image-extension matches and their mean logical size. They do not identify content or assume a typical photo size. Native rendering, keyboard/focus and Windows scaling acceptance remain manual.

## Radial storage views

Sunburst and Circles share the bounded hierarchy, byte metric, scope, selection, details, note previews and camera controls with Treemap. Sunburst uses sector angle for bytes, neutral bands for parents and colored terminal sectors that reach the outer edge. Circles uses one square-root byte scale across all depths; ancestor outlines enclose descendants without counting their bytes again. Its legend discloses the measured packing fraction and distinguishes gaps from free disk space. Structural shapes remain selectable for folder navigation. Empty or unavailable geometry reports no invented packing percentage. Representation controls wrap within narrow panels, and List remains the keyboard-accessible equivalent. Geometry fixtures prove conservation, proportional area, containment, nonoverlap and picking; populated rendering, interaction and Windows scaling acceptance remain manual.

Depth uses one application-owned value from one through six across Overview, Explorer and all map modes. The selector limits the loaded hierarchy and preserves the same byte total; readability limits may keep small groups collapsed earlier. Selection and details remain available when a selected descendant no longer has a drawn shape, with an explicit status message. Changing depth does not request a scan or replace the loaded tree.

## Explorer grid and table

Grid reuses the table's paged data, scope, filters, current index, inspection and cleanup checks. Tiles are flat divided cells using the existing surfaces, typography, swatches and file/folder icons. Their equal area is explicit; indexed byte values carry size. A visible outline and current-item semantics identify inspection, while checkboxes select files for cleanup review. One through eight columns follow the available width. Virtual positions, page requests and keyboard movement share one geometry model with the table. Column or representation changes reposition from the first visible item. Loaded filenames, modification dates and unknown states remain plain text; no content preview is loaded.

Explorer's Size control shares the map's logical/unique-allocation preference. Largest-first ordering follows the chosen metric through the core. Unknown allocation is labelled Unknown; incomplete positive evidence is labelled known and partial. Logical size bars retain their global logical scale and are omitted for allocation. Large files retains its explicit logical-size view. Loading and unavailable results remain distinct from an empty query, with a persistent retry action after failure. Native rendering, focus, scaling and measured device performance remain manual checks.

## Weighted Voronoi

Voronoi uses the same depth-limited frontier, current scope, snapshot, area metric, colors, inspection and camera controls. It draws a flat weighted power diagram; parent navigation remains available through the existing hierarchy and list routes. A damped Newton solver adjusts cell areas in a disposable worker. Small entries beyond the 120-cell detail budget share one neutral aggregate, retaining their memberships and indexed bytes. Its reserved synthetic identity opens the complete item list and never reaches a native command.

The legend identifies approximation, grouped frontier count, area discrepancy and worst relative cell error. Area discrepancy is half the sum of absolute differences between area shares and byte shares; worst error is relative to the intended area of one cell. Tooltips also show signed cell error. Accepted diagrams require discrepancy at most 0.2% and worst-cell error at most 5%; the solver aims more tightly. Unsupported size ranges, exhausted precision or unavailable workers offer Treemap/List. Unknown quality on empty data is not shown as measured zero. Filling, label fitting and picking share the returned convex polygons; labels render only when their box fits within a cell. Source geometry and worker-control fixtures do not establish populated native visual, focus, scaling or device-performance acceptance.

## Agent connection settings

Settings extends the existing divided form with Agents and permissions. Authorized connections use compact rows with plain-text paths, last use, expandable scope/limits and explicit rotation/revocation controls. Creation stays in the same form rhythm, using the existing Segoe UI typography, surfaces, borders, blue primary action and six-pixel radius. Credentials remain hidden until an explicit reveal, can be copied by an explicit action and are not persisted in frontend preferences. Creation and rotation use a separate native review dialog. No new sidebar or visual token system is introduced. Source diagnostics and frontend/native compilation do not establish native visual, focus or Windows scaling acceptance; those checks remain manual under the user's no-computer-use instruction.

## Shared inspection selection

Overview, every map and Explorer table/grid share a bounded inspection selection within the exact current analysis. A plain click replaces it, Ctrl/Meta+click toggles an item and Shift+click adds one. Focused item buttons also accept Ctrl/Meta+Space. A wrapping, compact strip reports the selected count, modifier hints and Clear inspection. Escape dismisses a folder-note preview first, then clears inspection. Native visual/keyboard/focus/scaling acceptance remains manual.

Folder selection outlines its represented frontier descendants through explicit parent relations, including when navigating inside that folder. Items outside the visible frontier remain selected; the count spans the current analysis. No overlapping folder-byte totals are summed. Table/grid and largest-item rows add an inset blue marker and expose their inspection state to assistive technology. Primary details remain singular. Root, depth, metric, color, filter and representation changes preserve inspection within an index; adopting another analysis clears it. At most 500 distinct native entry IDs are accepted atomically. Synthetic map groups keep their existing List/Open routes.

Inspection state and the cleanup-review checkboxes use separate sets. Clearing inspection leaves cleanup review intact. The cleanup footer explicitly names its own count; only its existing Review selection action prepares a native cleanup preview. A common cleanup tray remains pending.

## Treemap lasso and lens

The existing toolbar adds Pan, Lasso and Lens 2× controls in the same pressed-button group style. Lasso draws a freehand, automatically closed outline with a contrasting double stroke and light fill. It selects frontier regions with positive area inside that outline; bounding-box overlap or a border touch alone does not select an item. Ctrl/Meta toggles and Shift adds, captured at gesture start. Its batch updates only inspection state, shares the existing 500-item limit and clears singular details after acceptance. Synthetic regions are counted as skipped and retain their separate item-list route. No native cleanup plan is prepared by this tool.

The displayed outline is sampled and simplified to at most 256 points; selection uses that exact displayed polyline, with the final pointer position included. At most 350 frontier regions enter the geometric calculation. Crossed, degenerate or unavailable outlines report an error and preserve inspection. Gestures own one pointer and the starting camera, analysis and geometry context. Escape, pointer cancellation, lost capture, focus loss, map/root/index/depth/metric/viewport changes and camera navigation cancel an unfinished gesture. A second pointer cannot replace its owner. List/grid remains the keyboard alternative for multiple selection.

Lens 2× clips a circular local viewport and invokes the existing Treemap painter with a new doubled-scale camera. It redraws shapes, labels, search and inspection outlines from cached geometry; it never enlarges a bitmap. The base camera and measured byte scale remain unchanged. A center mark identifies the pointer's original world position. Pointer movement or keyboard camera movement requests drawing; idle has no animation loop. The lens is hidden while drawing a lasso or panning, and its legend identifies local magnification. The keyboard-focus position defaults to the map center. Native rendering, gesture/focus interaction, Windows scaling and device performance remain manual checks.

## Map context actions

Right-click opens a compact context menu for the region returned by the current view's existing picker. Shift+F10 and the Menu key use the visible selected item, or the map background when no selected region is available. The menu names its target and uses the existing canvas, border, radius, typography, selection surface and focus tokens. Native entries offer Inspect, Explore folder when applicable, Show in Explorer, Copy path and Open item list. A synthetic contents region offers its containing folder and the list; root/Voronoi aggregates offer only the list. Click and menu routes share one decoder, so aggregate identities cannot become native file actions. In narrow windows, the floating details pane stays below menus and dialogs.

Opening or dismissing the menu leaves inspection and cleanup-review sets intact. Choosing an action reuses the current inspection/navigation handlers, index-checked Explorer command and clipboard flow. Copy path retains exact-path checks and ignores cancelled, superseded or stale metadata replies. It reuses already loaded details for the same item. Menu dispatch checks the captured model instance, its command membership, geometry context and analysis; the application independently checks the expected analysis. No cleanup or arbitrary shell action appears in this menu.

The menu measures its actual box and clamps it to the viewport, with internal scrolling when needed. Keyboard focus starts at the first item; arrows wrap and Home/End move to the ends. Native buttons retain Enter/Space activation. Escape and Tab close the menu and return focus to the map before normal Tab movement. Outside pointer/focus/scroll events, window blur, camera changes and map/index/geometry changes dismiss it. Old callbacks cannot dismiss a newer menu. The list route moves focus into its workspace after the view changes, with interaction ownership checks. Native rendering, placement, focus, keyboard, clipboard and Explorer acceptance remain manual.

## Observed cloud filters

One compact native select joins the existing map toolbar and list/grid filter bar. It distinguishes all observed states, placeholders, observed recall flags, no observed recall flag, not a detected placeholder and unknown state. Its selection stays application-owned across representations, folders, snapshots, metrics and colors; Reset filters restores all states. Unknown evidence is never labelled local or online-only, and no-recall flags do not prove complete local content. No new color mode, icon family or decorative badge is introduced.

Maps encode the matching indexed leaf bytes and dates, with structural folders grouping those descendants. An exact remainder retains matching entries beyond the bounded hierarchy. The legend distinguishes these filtered areas from the full summary/detail totals; the Overview caption names Full folder or Full item. The item list matches each entry's own cloud observation and searches the whole current scope when a cloud filter is active. Type labels identify file/folder placeholders; details expose the observed cloud state. Unknown allocation reads Unknown, with positive partial evidence labelled separately.

Changing cloud filters preserves inspection and cleanup-review sets. The previous geometry clears while a new projection loads, and its identity changes so pending menus, gestures and workers cannot retain it. Loading and failed/cancelled projection states remain distinct from a measured zero-byte result, with an inline Retry map action. Existing toolbar wrapping, select styles, list geometry and focus tokens are reused. Real-provider behavior, native visual/keyboard/focus acceptance and Windows scaling remain manual checks.

## Recorded history playback

History's Playback action expands the existing comparison column into one full-width root map. A compact wrapping toolbar offers Play/Pause, Previous, Next, a native speed select and Loop. A labelled native range identifies the selected capture and saved date. The root, recorded logical bytes and measurement provenance sit above the 320px map, with partial coverage in text and ranked names in a disclosure. Existing map geometry, category colors, panel borders, spacing and focus tokens are reused by playback and comparison through one renderer.

Playback covers compatible captures on the loaded history page; its caption explains how to choose another page or root. Each frame is real, with no interpolated bytes or dates. Maps share the largest recorded root scale within the selected accounting group. Legacy comparability is explicitly unverified, and neutral plot area is not free disk space. Play waits for each bounded metadata response, pauses when the document becomes hidden or an operation starts, and disposes pending timers/reads when leaving. Open full snapshot is an explicit operation. Entering Playback routes displaced focus to its first enabled control. Reload returns displaced focus only while its request remains current; a later user focus choice is preserved. Back to captures restores the existing capture-list focus route. These are source behaviors; native rendering, actual playback timing, keyboard/focus and Windows scaling remain manual acceptance.

## Reviewed snapshot retention

History adds one collapsed Snapshot retention disclosure above its existing workspace. Opening it loads the selected history group's persisted preference. A wrapping form offers All saved captures or a bounded count of the newest saves; saving the preference and reviewing removals are separate actions. The group path, saved-capture count and reload state remain visible. Existing Segoe UI typography, panel borders, spacing, form fields and danger buttons are reused.

Review shows at most 100 exact captures in a keyboard-scrollable table with capture ID, saved date, logical size and Complete/Partial coverage. The total eligible count is explicit, and later batches require a fresh review. A separate checkbox acknowledges permanent loss of those historical records before the Remove action becomes available. Source files remain on disk; Compact remains separate and no freed-space guarantee is shown. Edits, reload, disabled operation state and closing invalidate the review. Entry/reload/cancelled-action focus uses the existing owned-focus conventions. Native visual, keyboard/focus and Windows scaling acceptance remain manual.
## Calendar and observed diary

History adds Calendar and Diary to the existing Compare/Playback secondary controls. Each uses the full workspace width while keeping the existing sidebar, theme tokens and snapshot selection. Reload captures provides recovery when another window retires history. The capture selector is explicitly limited to the loaded history page; the underlying month/day reads cover the complete selected capture, and the diary can page older observations within its retained group.

Calendar uses a labelled native UTC month input, month navigation and native day buttons in a Monday-first grid. Each day shows file count and recorded logical size; a small accent bar compares sizes within that month. Selected days use a border and pressed semantics, with the existing visible focus style. Unknown dates and outside-month totals are distinct. A bounded, keyboard-scrollable day table shows recorded paths, sizes, UTC modification times and the existing cloud labels. It offers no current-file action. Root size, save time, measurement time, coverage and accounting remain separate, and the copy distinguishes cohorts from bytes written or evidence of use.

Diary uses divided observation rows with explicit baseline, incompatible, partial and unknown-accounting states. Ranked paths describe recorded changes without attributing a cause or actor, and disclose overlapping folder totals. Inspect context opens the existing coordinated comparison at the opaque historical scope. The comparison owns its pair independently of the loaded selectors, so older diary pairs remain valid; Back to diary restores the anchor and page. Returning to captures preserves the user's capture selection. Opening a full snapshot is an explicit operation. Async replies and displaced-focus restoration require a current owner; loading, cancellation, failure, empty and operation-paused states stay distinct. Native rendered composition, pointer/keyboard/focus, scaling and device performance remain manual acceptance.

## Live observation strip

People monitoring an analyzed root can enable Live in a compact strip above the existing workspace. The root path and written state lead; Start Live changes to Resynchronize and Stop Live. The strip remains visible across navigation while active. Start Live is available from indexed analysis views. An error remains readable when the idle controls are hidden. It reuses Segoe UI, 12 px status text, theme surfaces, thin borders and existing button/focus styles, with wrapping controls and measurement rows. No animation, new palette or decorative panel is added. A selected folder follows its unique native directory identity when possible; an unavailable context returns to root. File selections and old indexed replies are invalidated on publication.

The secondary row shows the last root logical total, observed net change and both UTC measurement dates. Exact byte strings remain in titles; missing compatible evidence says Unavailable and unverified coverage is explicit. Lost events and requested resynchronization have written feedback. Starting, watching, stopping, hidden-stop and error states are distinct. Stop retains the last measurement and requires explicit restart. Control focus is restored only while its owner is current and focus was displaced. Native hiding/minimizing, page reload and component disposal request shutdown. Rendering, native keyboard/focus and scaling remain manual acceptance.

## Volume measurements

Welcome, Overview and the compact drive summary use measured whole-volume total, used and free counters. They never derive used space by mixing a caller quota with whole-volume free space. Available to you is a separate row. Existing rings render only when a positive measured total exists; unavailable counters remain explicit text. Overview and Welcome show the observation date, distinguishing a volume measurement from caller-only availability. Exact byte titles complement rounded labels. Existing surfaces, typography and spacing are retained; no new dashboard or palette is introduced. Native rendering, quota/device cases and scaling remain separate acceptance.

The populated Overview adds an initially closed Space account section below the map. Explain space requests the analyzed root's known file allocation, fresh volume used bytes and signed remaining difference. Selected drive remains a separate heading because its picker need not match the analyzed root. Three aligned values stack in narrow windows; exact-byte titles accompany rounded labels. Coverage, accounting revision support, exclusions, access issues and both measurement dates qualify the result. The comparison identifies folder coverage, a partial volume index or a full volume index. The context definition list can show independent Recycle Bin counters for the containing local drive. The panel separates the saved file measurement from the current volume read and displays each available date. The difference is neither clamped nor described as reclaimable space.

Context and possible contributors is a secondary disclosure for hardlink paths, cloud metadata, unmeasured records, caller availability and independent reserve counters. Unmeasured explanations are labelled as possibilities. Unknown allocation and unavailable native reads remain explicit. Opening, reload, cancellation, pause and failure have distinct states; no idle query or file action is added. Controls reuse existing tokens and restore displaced focus only for the owning request. Rendered composition, keyboard/focus, assistive technology and Windows scaling remain manual acceptance under the user's no-computer-use instruction.

## Agent export permission

Agent connection creation exposes an independent, initially unchecked Export indexed metadata as CSV permission beside the existing metadata/scan controls. The native confirmation includes the resulting export capability. Existing connections are not upgraded. The backend enforces this permission independently of the form; rendering and native consent interaction remain manual acceptance.

## Recovery copy discovery

Overview places a closed Recovery copies section beside the existing space explanation. Query copies explicitly requests Windows metadata for the analyzed root's containing volume. The root and check date remain visible, with distinct loading, cancellation, pause, transport failure and native-unavailable states. The section reuses existing typography, panels, borders, buttons and focus styles. No copy query runs while closed or on an idle timer. A compact recovery guide follows a completed or failed query and names the Windows preview and separate-destination steps.

A compact table presents reported copy IDs, optional provider IDs, recorded UTC dates and written Yes/No/Unknown flags for Previous Versions and persistence. Long identifiers wrap within fixed table columns. An empty completed query says no records were returned; limited or timed-out enumeration explicitly remains incomplete. The first bounded provider prefix is sorted by known recorded date, without claiming it contains the newest copies. Advice directs people to Windows Previous Versions or their backup application's recovery controls and a separate destination. No restore, overwrite, purge or elevation action is introduced by discovery. Native rendering, populated providers, keyboard/focus, assistive technology and Windows scaling remain manual acceptance.

## Chart color and operation feedback refinement

The user explicitly keeps the stable sidebar behavior. The graph refinement changes category/ramp colors, not map geometry, filters, measurements, selection or saved color modes. The file-type donut, ranked rows, five shared map painters and graphic/history exports reuse the palette. File-type rows repeat the measured share as a thin bar below the name, using the matching ring color and the full logical total. Measured volume rings blend the existing blue role into violet within the actual used arc; the rest stays neutral. History adds a light area under the recorded line, separate latest-capture markers and a text legend. Growth/reduction badges pair color with Grew/Shrank text; unknown coverage retains explicit wording. Theme-aware chart line/badge roles supplement the existing accent, which remains reserved for interactions.

Operation progress is scoped to the current native operation ID. The core sends actual copy, destination-readback and source-recheck byte counters as decimal strings; the desktop coalesces updates while retaining phase boundaries. The UI rejects malformed or out-of-range counters rather than rounding. Recorded results separate confirmed copy counts, verified bytes, original outcomes, publication uncertainty and cleanup problems, with no promise of full metadata restoration or immediate freed space. Cleanup and the active-operation notice link directly to the existing human review section, with owned focus/scroll after navigation. The approval boundary and sidebar behavior are unchanged.

## Application location breakdown

Application evidence carries Current or Captured provenance. Live analysis reads current registration claims. A saved snapshot uses only the evidence recorded with it, keeping its registration-read window separate from the indexed measurement date. Older snapshots or failed evidence capture show an explicit unavailable state; they never fall back to the current Windows registry or display a measured zero. Existing app categories, colors, list, chart and scope controls are reused. Historical views keep cleanup disabled. Native visual, keyboard and scaling acceptance remain manual.

The supported HTTP cache category offers Review supported cache files for live analyses with a unique profile location and no overlapping application claims. It opens the existing Cleanup workspace with that folder scope and no automatic selection. The review states that Explorer file filters are not carried across and that only the existing seven-day external Blockfile recipe applies. Application name and the recipe lead the contextual heading; All cleanup rules restores the generic rule chooser. Category counts are storage measurements, not a promise that the recipe can clean that amount. Preview recomputes current application context, then uses the shared exact-file plan and human confirmation. Main sidebar behavior is unchanged. Native interaction and scaling acceptance remain manual.

The chart and list select the same application. Its detail panel shows installation, profile data, supported HTTP cache, logs and unknown or ambiguous claims. Existing blue, gold, teal, pink and slate paints distinguish these categories. Thin bars in the list express exclusive bytes as a share of the indexed total and split the share by category. Shared claims keep a separate label. Missing categories say No measurement. The selected application has a separate stacked bar showing its own exclusive logical bytes. Supported Firefox local profiles can contribute HTTP cache measurements without exposing a cleanup action. The panel explains when a recorded cache measurement is unavailable for review. The detail panel names the location evidence and whether it came from the current registrations, the analysis or a saved snapshot.

The detail panel sits beside the chart at wide window sizes and stacks above the list at narrower widths. The list highlights the selected application when it is on the current page. The panel states when a selection is beyond the chart limit or when it has no positive exclusive measurement to plot. Changing the analysis, folder or filters clears the selection. Profile data includes unclassified content. Known profile categories use supported current-user Windows layouts.

## Cleanup and recorded operations

Cleanup is available without a loaded scan. A compact button group selects Candidates, Activity, Agent plans or Transfers; only the active section mounts, so hidden sections perform no queries or polling. Candidates retain the existing rule/bin controls and still require a current scan before index-based actions. Activity retains historical journal restoration. Human agent review moves out of Settings into this workspace; Settings links to it beside connection permissions. Global progress links retain focus ownership when opening the review heading, and a recorded operation can request its exact plan by ID without granting authority.

The local cleanup confirmation dialog becomes a result view after execution. A flat grid shows selected logical bytes, confirmed Recycle Bin or permanent outcomes, verified duplicate keepers and the reviewed estimate for single-link allocation. A separate row shows the signed change in whole-volume free bytes, its two observation times and any unavailable measurement. The row identifies that the volume also reflects other disk activity. A compact notice names confirmed outcomes whose journal result could not be recorded. When the dialog still owns focus, the result opens at its heading.

The exact plan review has a quiet Check evidence action above the approval controls. Its inline status reports the last observation for the selected plan and shows a clear recovery step when evidence is unavailable. Changing plans clears that status. Approval and execution retain their own current checks.

Transfers uses a bounded list/detail composition with existing 20px spacing, 8px panel corners, blue/violet/teal status roles and a stacked layout below 1180px. The native list returns 20 rows; each file page returns at most 50. Source/destination previews are labelled as recorded context, while full paths, volume identity, dated caller capacity and metadata profile remain in the selected detail. Destination groups mount only when their disclosure opens. The file table scrolls within a keyboard-focusable region rather than widening the window. Loading, retry, empty, invalid-evidence and interrupted states have explicit text. Unknown connection/content status never becomes connected, zero or restorable. Recorded publication counts do not claim current file availability or freed space. The sidebar and chart palette remain unchanged.

A single search field above the lists matches recorded file names and source or destination paths. Published copies only applies the same filter inside each operation. Each search examines up to 100 operations, with a continuation when older records remain. An empty batch offers that continuation. Paging returns displaced focus to the workspace heading. Search operates on catalogue records and leaves the archive disconnected if it was disconnected.

Transfers shows a collapsed Recovery vault quota row with estimated usage and the configured limit. Expand it to set a positive byte limit or clear the limit. Interrupted copies remain in the estimate. Reaching the limit blocks new archive plans and the separate Windows capacity check still applies.

Transfer details label the last recorded destination observation and the separate current connection status. The file table describes an empty page or a filter with no matches in its own row.

The Recovery vault disclosure also shows the configured review period. Each published archive copy labels its review date in the file table. Retention review due filters the existing search and the operation list counts overdue copies. Review dates use the recorded publication rather than the time a plan was prepared. The setting changes review dates without removing copies.

The exact restore review shows the original path and the planned output name for each file. For a keep-both proposal it also shows the selected conflict policy above the file table. The recorded transfer table labels the original path beneath the recorded output name. The copy must use the reviewed name in the original parent.

The exact plan review uses the core execution-profile state for its approval button. The separate Windows confirmation names the action, source, destination and manifest hash. It describes the selected original handling and the two-minute window for the connection to request the start. Historical planning-only proposals show a request for a fresh plan.

The inspection selection exposes Transfer with the selected count. Its inline disclosure lists connected NTFS destinations on other volumes and the measured caller availability when known. The same control acts as the drag handle. Clicking or dropping on a drive opens the native folder picker and then the exact plan review. Keeping originals is the default. Recycling originals requires an explicit choice and stays behind verified copying. The desktop-owned review offers a separate start action after approval.

The selection drag uses pointer capture in the current window. Tauri's native Explorer drop handler remains enabled for folder scanning. [Tauri drag and drop configuration](https://v2.tauri.app/reference/config/#dragdropenabled)

Transfers offers checkboxes for recorded published archive copies and holds the selection while paging through one operation. Keep both is an explicit conflict choice. Review restoration prepares the exact plan using fresh observations of the chosen copies, and the existing plan review shows their output names. Starting requires a separate approval and Start restoration.

## Reading and control hierarchy

The storage workbench uses open sections, aligned rows and separators instead of a framed card for every information group. Overview and application sections use plain secondary navigation with an active underline. Summary headings use sentence case and existing title sizes; list text uses 13px and supporting metadata generally 12px. The black theme, chart palette, original artwork and main sidebar behavior remain in place.

The navigation rail uses a violet-tinted pearl surface in light mode and an obsidian surface with violet near the wordmark in dark mode. The original mark leads into the Commands launcher and its shortcut. A short accent stroke identifies the active destination. A quiet separator precedes Duplicates. Settings and the rail toggle stay together at the bottom. The expanded and collapsed rail keep their 224px and 64px widths.

Overview pairs a compact drive toolbar with a title line above the analytical panels. The title area groups the active path, scan state and scope actions. Scan activity is a compact disclosure inside that area and only requests records while open. Before the first analysis, the Scan profile control sits beside the scan actions. The volume reading uses its own panel and the existing capacity colors.

The folder picker sits below the drive reading with a shared divider. The charts get the wider column, and the column layout follows the available workspace width after the sidebar. File type labels wrap below the ring when the panel is narrow. Empty file-type data is explained in place. The Explorer map controls sit on a single flat surface separated from the map by a rule.

The rail groups destinations under Inspect and Review. It keeps Settings and the collapse control at the foot. The first-scan view puts the scan actions beside the selected drive's measured capacity on one surface. In Overview, drive readings and scope counts share a surface while the file type chart and rankings have their own wider column. Explorer separates chart actions from map settings at desktop widths where they need two lines. At wider canvas widths they share a line.

The root summary presents Storage change and Cleanup candidates as operational rows. A compatible history group supplies the latest comparable logical change and a forecast when supported. Open trends carries its saved capture into History, including when that capture falls outside the first page. Cleanup candidates checks Old files on request and presents the current logical total, risk, date and coverage. Its review action opens the existing rule without selecting files.

The header groups location controls and scoped search. Search and its advanced editor appear in indexed-file views, where they apply. Saved views stay globally accessible. The first scan remains a primary action; Rescan is secondary after an index is available. Secondary header actions are quiet, with visible hover and keyboard focus.

The map keeps a native representation selector, List/Grid, current selection tools, export and inspection directly available. Area, depth, cloud filtering, height and color live in a native View options disclosure. Its closed summary still names the active encodings and indicates a cloud filter. No filter, selection or scan behavior changes when opening this disclosure. Map navigation controls and operations sections use underlines instead of nested outlined button groups.

The application scatter uses the available width, with a minimum height of 318px and 14px axis labels. Tick positions and points use the same logarithmic scales. Horizontal ticks thin out when space is tight. The arrow keys traverse points by their position along the corresponding axis, including coincident points. Enter or Space selects the focused point. Keyboard pagination returns focus to the corresponding enabled page control after a response. Native rendering, keyboard interaction and Windows scaling remain manual checks.

View files explicitly opens the existing Explorer table within the current folder. It adds the selected application ID to the applied expression and includes the matching installation and profile locations in scope. The detail panel and the list offer that action. Supported cache review is in the detail panel for eligible records.

## Cleanup review tray

Review tray sits beside Saved in the workspace toolbar. Its count stays visible across views. The tray opens below the active workspace as a compact section with source disclosures, folder headings and aligned file rows. Candidate pages use one Add to review tray action. Explorer checkboxes update the tray directly. Preparation opens the existing native confirmation dialog and lists the sources and retained copies.

The simulation shows indexed logical size and the remaining logical size on the same scale. A separate figure shows known indexed allocation. Review target is an optional disclosure for logical size or indexed allocation. The tray uses the existing light and black theme tokens, visible focus and compact controls. Columns stack at narrower widths. Populated rendering, keyboard interaction and Windows scaling require manual review.

## Cloud accounts

Settings presents each connection as a collapsed row with its current state. The OneDrive row reveals a public client ID field, a sign-in code, or a read-only browser according to the connection state. Remote quota uses the existing accent for the measured share and always includes the corresponding size labels. It stays outside Overview and Explorer so remote quota and local allocation retain their own contexts.

OneDrive, Google Drive and Dropbox share one accordion. Google Drive and Dropbox open system-browser consent and keep the waiting status in the active row. All three use the same quota, folder list and pagination. Disconnect removes the local credential. Revocation has its own explicitly labelled action and, when performed inside Voldiq, asks for confirmation. The layouts reuse the Settings separators, action styles and responsive controls.

The browser uses a bounded, labelled file-list region with inline folder actions, a parent action and pagination. Folder navigation moves focus to the new heading. The OneDrive row uses existing typography, borders, focus and action styles. Windows layout, keyboard interaction and scaling remain subject to manual review.

Cloud recycling keeps the file list compact. Selecting a file focuses a single review area, which names the file, folder, size and provider destination. Provider consent and final Windows confirmation have separate actions. The review warns that removing a cloud file can affect synced copies and identifies Dropbox's recovery area as Deleted files. The list stays in the same folder after a confirmed submission.
