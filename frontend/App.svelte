<script lang="ts">
  import { invokeIndexed, setIndexContext, type IndexId } from './lib/index-context';
  import { onMount, tick } from 'svelte';
  import { readStorageUnits, setStorageUnits, type StorageUnits } from './lib/storage-units';
  import { Channel, invoke, isTauri } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { getCurrentWindow, type Theme } from '@tauri-apps/api/window';
  import { readPlanProgress } from './lib/plan-progress';
  import Icon from './components/Icon.svelte';
  import Overview from './components/Overview.svelte';
  import StorageMap from './components/StorageMap.svelte';
  import ScanWelcome from './components/ScanWelcome.svelte';
  import SharedScans from './components/SharedScans.svelte';
  import ScanSchedules from './components/ScanSchedules.svelte';
  import ScanPauseControl from './components/ScanPauseControl.svelte';
  import type { ScanControlView } from './lib/scan-control';
  import BrandMark from './components/BrandMark.svelte';
  import ScanProfileSelect from './components/ScanProfileSelect.svelte';
  import { parseScanProfile, type ScanProfile } from './lib/scan-profile';
  import FileTable from './components/FileTable.svelte';
  import MinimumSizeField from './components/MinimumSizeField.svelte';
  import AdvancedSearch from './components/AdvancedSearch.svelte';
  import SavedWorkspaces from './components/SavedWorkspaces.svelte';
  import CommandPalette from './components/CommandPalette.svelte';
  import WorkspaceHelp from './components/WorkspaceHelp.svelte';
  import {
    detachedQuery,
    restoreWorkspace,
    workspaceContextIsCurrent,
    type CatalogState,
    type ViewSpec,
    type Workspaces,
    type RecordRef,
    type SavedView,
    type Destination,
  } from './lib/workbench';
  import { destinations, paletteCommands, type PaletteCommand } from './lib/command-palette';
  import type { SearchDraftRequest } from './lib/search-editor';
  import CloudFilterSelect from './components/CloudFilterSelect.svelte';
  import FolderComposition from './components/FolderComposition.svelte';
  import Duplicates from './components/Duplicates.svelte';
  import CleanupPreviewDialog from './components/CleanupPreview.svelte';
  import CleanupTray from './components/CleanupTray.svelte';
  import { addToTray, type TrayGroup, type TraySource, type TrayTarget } from './lib/cleanup-tray';
  import CleanupRules from './components/CleanupRules.svelte';
  import CustomCleanupRules from './components/CustomCleanupRules.svelte';
  import EmptyFolders from './components/EmptyFolders.svelte';
  import {
    defaultReviewWeights,
    readReviewWeights,
    type ReviewWeights,
  } from './lib/review-priority';
  import type { ApplicationCleanupContext } from './lib/applications';
  import RecycleBin from './components/RecycleBin.svelte';
  import CleanupActivity from './components/CleanupActivity.svelte';
  import RestorationDialog from './components/RestorationDialog.svelte';
  import AgentConnections from './components/AgentConnections.svelte';
  import AgentPlanReview from './components/AgentPlanReview.svelte';
  import TransferSelection from './components/TransferSelection.svelte';
  import FolderNotes from './components/FolderNotes.svelte';
  import FileInspection from './components/FileInspection.svelte';
  import FolderBudget from './components/FolderBudget.svelte';
  import LiveControl from './components/LiveControl.svelte';
  import ReportExport from './components/ReportExport.svelte';
  import GraphicExport from './components/GraphicExport.svelte';
  import type { GraphicCapture, GraphicContext, GraphicScene } from './lib/graphic-export';
  import { reportSelection } from './lib/report-export';
  import { volumeMeasurement, volumeCaller } from './lib/volume-space';
  import type { LiveObservation } from './lib/live-session';
  import ProtectedFolders from './components/ProtectedFolders.svelte';
  import WindowSettings from './components/WindowSettings.svelte';
  import WindowsUpdates from './components/WindowsUpdates.svelte';
  import LocalNetwork from './components/LocalNetwork.svelte';
  import { readRecentPaths, rememberPath } from './lib/recent-paths';
  import { overviewQueries, detailQueries } from './lib/queries';
  import { createNavigationRefresh } from './lib/navigation-refresh';
  import { scopedFileQuery } from './lib/file-query';
  import { storageNodes } from './lib/storage-nodes';
  import { cloudLabel, entryKindLabel } from './lib/cloud';
  import { fileSizeLabel } from './lib/file-size';
  import type { MapCommand } from './lib/map-menu';
  import {
    emptyExploration,
    explorationIds,
    updateExploration,
    type Exploration,
    type SelectionOperation,
  } from './lib/exploration';
  import { categoryPaint, categoryLabel, visualPaint, type ColorMode } from './lib/storage-map';
  import {
    bytes,
    date,
    type Entry,
    type Details,
    type SelectedDetails,
    type FileTypes,
    type Overview as OverviewData,
    type Issue,
    type Page,
    type Progress,
    type Query,
    type CloudFilter,
    type Volume,
    type Snapshot,
    type CleanupPreview,
  } from './lib/types';
  type View = Destination;
  type ScanFolder = { path: string; identity: [string, string] };
  type ScanSource =
    | { kind: 'favorite'; reference: RecordRef }
    | { kind: 'drop'; folder: ScanFolder }
    | { kind: 'lan'; request: string };
  type FolderDrop =
    | { kind: 'idle' }
    | { kind: 'checking' }
    | { kind: 'ready'; folder: ScanFolder }
    | { kind: 'error'; message: string };
  const navigation = destinations.filter((item) => item.id !== 'settings');
  const inspectionDestinations = new Set<View>(['overview', 'explorer', 'large']);
  const navigationGroups = [
    { label: 'Inspect', items: navigation.filter((item) => inspectionDestinations.has(item.id)) },
    { label: 'Review', items: navigation.filter((item) => !inspectionDestinations.has(item.id)) },
  ];
  let view = $state<View>('overview');
  const indexedView = $derived(view === 'overview' || view === 'explorer' || view === 'large');
  $effect(() => {
    if (!indexedView) advancedOpen = false;
  });
  let expanded = $state(true);
  let storageMode = $state<'installed' | 'portable' | 'ephemeral' | null>(null);
  let volumes = $state<Volume[]>([]),
    volumePath = $state(''),
    scanPath = $state('');
  let defaultDrive = $state('');
  let scanMode = $state<'auto' | 'directory'>('auto');
  let scanConcurrency = $state<number | 'auto'>('auto');
  let scanProfile = $state<ScanProfile>('auto');
  let recentPaths = $state<string[]>([]);
  let operation = $state<Progress | null>(null),
    scanId = $state<number | null>(null);
  let indexId = $state<IndexId | null>(setIndexContext(null));
  let folderDrop = $state.raw<FolderDrop>({ kind: 'idle' });
  let draggingFolder = $state(false);
  let folderDropRequest = 0;
  let ready = $state(false),
    revision = $state(0),
    scope = $state(0);
  const emptyFileTypes: FileTypes = {
    items: [],
    total_bytes: 0,
    total_files: 0,
    total_folders: 0,
    largest_files: [],
    largest_folders: [],
  };
  let directory = $state<Details | null>(null),
    details = $state<SelectedDetails | null>(null);
  let indexSource = $state.raw<OverviewData['index_source'] | null>(null);
  let fileWorkspace = $state<HTMLDivElement>();
  let detailsPanel = $state<HTMLElement>();
  let children = $state<Page>({ items: [], total: 0 }),
    types = $state<FileTypes>(emptyFileTypes);
  let branches = $state<OverviewData['branches']>([]);
  let text = $state(''),
    extension = $state(''),
    withoutExtension = $state(false),
    minSizeBytes = $state(100 * 1_048_576),
    largeKind = $state<'file' | 'directory'>('file'),
    before = $state(''),
    sort = $state<Exclude<NonNullable<Query['sort']>, 'allocated'>>('size');
  let cloudFilter = $state<CloudFilter | null>(null);
  let searchExpression = $state('');
  let advancedOpen = $state(false);
  let advancedButton = $state<HTMLButtonElement>();
  let savedButton: HTMLButtonElement;
  let savedOpen = $state(false),
    paletteOpen = $state(false),
    savedLoading = $state(false);
  let helpOpen = $state(false);
  let guideDismissed = $state(false);
  let catalog = $state.raw<CatalogState>({ kind: 'loading' });
  let catalogEpoch = 0,
    workspaceLoadToken = 0;
  let paletteOpener: HTMLElement | null = null;
  let helpOpener: HTMLElement | null = null;
  let appliedSearchKey = $state<string | null>(null);
  let searchProblem = $state<{ key: string; message: string } | null>(null);
  let pendingSearchKey: string | null = null;
  let mapCloud = $state<CloudFilter | null>(null);
  let cloudProblem = $state('');
  let error = $state(''),
    issues = $state<Issue[]>([]),
    showIssues = $state(false);
  let excluded = $state(''),
    theme = $state<Theme>('light'),
    sizeMode = $state('logical'),
    storageUnits = $state<StorageUnits>('binary'),
    reduceMotion = $state(false);
  let themeReady = $state(false);
  let windowThemeUpdate = Promise.resolve();
  let search = $state<HTMLInputElement>();
  let refreshToken = 0;
  let interactionToken = 0;
  let scanRequest = 0;
  let mapNavigation = $state(false);
  let mapMode = $state<import('./lib/storage-map').StorageView>('treemap');
  let mapDepth = $state<import('./lib/storage-map').StorageDepth>(6);
  let mapColorMode = $state<ColorMode>('size');
  let explorerMap = $state(false);
  let fileRepresentation = $state<'table' | 'grid'>('table');
  let mapMetrics = $state<OverviewData['map_metrics']>([]);
  let showMapList = $state(false);
  let chartExpanded = $state(false);
  const visualExplorer = $derived(ready && view === 'explorer' && explorerMap);
  const chartFocused = $derived(visualExplorer && chartExpanded);
  const quietScan = $derived(
    visualExplorer &&
      operation?.phase === 'complete' &&
      operation.index_id === indexId &&
      !operation.previous &&
      operation.errors === 0 &&
      !operation.activity_unavailable &&
      indexSource?.observation?.complete === true,
  );
  $effect(() => {
    if (view !== 'explorer' || !explorerMap) chartExpanded = false;
  });
  const navigationRefresh = createNavigationRefresh();
  let analysisBusy = $state(false);
  let liveBusy = $state(false);
  let liveObservation = $state<{ entries: number; measured_at: number | null } | null>(null);
  const entryCount = $derived(liveObservation?.entries ?? operation?.entries ?? null);
  let agentOperation = $state<number | null>(null);
  let agentNotice = $state('');
  let growthNotice = $state<number | null>(null);
  let scheduledCleanupNotice = $state<number | null>(null);
  async function openScheduledScans(): Promise<void> {
    navigate('settings');
    await tick();
    const heading = document.getElementById('scheduled-scans-title');
    heading?.focus({ preventScroll: true });
    heading?.scrollIntoView({ block: 'start', behavior: 'auto' });
  }
  let reviewWeights = $state.raw<ReviewWeights>(defaultReviewWeights);
  let applicationCleanup = $state<{ indexId: IndexId; context: ApplicationCleanupContext } | null>(
    null,
  );
  let dashboardCleanupIndex = $state<IndexId | null>(null);
  let requestedPlanId = $state<string | null>(null);
  const cleanupSections = [
    { id: 'candidates', label: 'Candidates' },
    { id: 'custom-rules', label: 'Custom rules' },
    { id: 'empty-folders', label: 'Empty folders' },
    { id: 'activity', label: 'Activity' },
    { id: 'requests', label: 'Agent plans' },
    { id: 'transfers', label: 'Transfers' },
    { id: 'windows', label: 'Windows tools' },
  ] as const;
  let cleanupSection = $state<(typeof cleanupSections)[number]['id']>('candidates');
  let historical = $state<Snapshot | null>(null);
  let startingTrend = $state.raw<Snapshot | null>(null);
  let exploration = $state.raw<Exploration>(emptyExploration(null));
  const explored = $derived(explorationIds(exploration, indexId));
  let trayGroups = $state.raw<readonly TrayGroup[]>([]);
  let trayTarget = $state.raw<TrayTarget | null>(null);
  let trayOpen = $state(false),
    trayPreparing = $state(false);
  let trayPrepareId = $state<number | null>(null),
    trayButton = $state<HTMLButtonElement>();
  let trayProblem = $state('');
  let trayGeneration = 0,
    trayCancelRequested = false;
  const selection = $derived(new Set(trayGroups.flatMap((group) => group.selection)));
  let cleanupPreview = $state<CleanupPreview | null>(null);
  let cleanupNeedsRefresh = false;
  let restoreReceipt = $state<number | null>(null);
  let restoreNeedsRefresh = false;
  async function loadWorkspaces(): Promise<void> {
    const owner = ++catalogEpoch;
    catalog = { kind: 'loading' };
    if (!isTauri()) {
      catalog = { kind: 'failed', message: 'Saved workspaces are available in the desktop app.' };
      return;
    }
    try {
      const value = await invoke<Workspaces>('list_workspaces');
      if (owner === catalogEpoch) catalog = { kind: 'ready', value };
    } catch (problem) {
      if (owner === catalogEpoch) catalog = { kind: 'failed', message: String(problem) };
    }
  }
  function adoptWorkspaces(value: Workspaces): void {
    catalogEpoch += 1;
    catalog = { kind: 'ready', value };
  }
  function workspaceContext() {
    return {
      indexId,
      scope,
      query,
      owner: interactionToken,
      revision: catalog.kind === 'ready' ? catalog.value.revision : null,
    };
  }
  async function loadWorkspace(reference: RecordRef): Promise<void> {
    if (
      !ready ||
      indexId === null ||
      analysisBusy ||
      savedLoading ||
      catalog.kind !== 'ready' ||
      reference.revision !== catalog.value.revision
    )
      return;
    const request = workspaceContext(),
      token = ++workspaceLoadToken;
    savedLoading = true;
    try {
      const item = await invoke<SavedView>('load_workspace', { reference });
      if (
        token !== workspaceLoadToken ||
        !ready ||
        analysisBusy ||
        !workspaceContextIsCurrent(request, workspaceContext())
      )
        return;
      const next = restoreWorkspace(item.spec, scope);
      invalidateRefresh();
      const owner = invalidateInteraction();
      view = next.view;
      scope = next.scope;
      text = next.text;
      searchExpression = next.expression;
      extension = next.extension;
      withoutExtension = next.withoutExtension;
      cloudFilter = next.cloud;
      minSizeBytes = next.minSizeBytes;
      largeKind = next.largeKind;
      before = next.before;
      sort = next.sort;
      sizeMode = next.metric;
      mapDepth = next.depth;
      mapColorMode = next.color;
      if (next.mapMode !== null) mapMode = next.mapMode;
      explorerMap = next.explorerMap;
      fileRepresentation = next.fileRepresentation;
      advancedOpen = false;
      savedOpen = false;
      details = null;
      showMapList = false;
      void refresh(scope);
      await tick();
      if (
        owner === interactionToken &&
        request.indexId === indexId &&
        document.activeElement === document.body
      )
        fileWorkspace?.focus({ preventScroll: true });
    } catch (problem) {
      if (token === workspaceLoadToken && workspaceContextIsCurrent(request, workspaceContext())) {
        report(problem);
        void loadWorkspaces();
      }
    } finally {
      if (token === workspaceLoadToken) savedLoading = false;
    }
  }
  function openSaved(): void {
    if (trayPreparing) return;
    savedOpen = !savedOpen;
    if (savedOpen) {
      advancedOpen = false;
      trayOpen = false;
      void loadWorkspaces();
    }
  }
  function closeSaved(): void {
    savedOpen = false;
    const owner = interactionToken;
    void tick().then(() => {
      if (owner === interactionToken && document.activeElement === document.body)
        savedButton?.focus({ preventScroll: true });
    });
  }
  function closePalette(restore = true): void {
    paletteOpen = false;
    const owner = interactionToken,
      opener = paletteOpener;
    if (restore)
      void tick().then(() => {
        if (
          owner === interactionToken &&
          opener?.isConnected &&
          document.activeElement === document.body
        )
          opener.focus({ preventScroll: true });
      });
  }
  function openPalette(): void {
    if (analysisBusy || cleanupPreview || restoreReceipt !== null || showIssues || helpOpen) return;
    if (paletteOpen) {
      closePalette();
      return;
    }
    if (document.querySelector('dialog[open], [role="dialog"][aria-modal="true"]')) return;
    paletteOpener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    paletteOpen = true;
    void loadWorkspaces();
  }
  function openHelp(): void {
    if (
      helpOpen ||
      (!paletteOpen && document.querySelector('dialog[open], [role="dialog"][aria-modal="true"]'))
    )
      return;
    helpOpener = paletteOpen
      ? paletteOpener
      : document.activeElement instanceof HTMLElement
        ? document.activeElement
        : null;
    if (paletteOpen) closePalette(false);
    helpOpen = true;
  }
  async function closeHelp(): Promise<void> {
    helpOpen = false;
    const opener = helpOpener;
    helpOpener = null;
    await tick();
    if (helpOpen || document.activeElement !== document.body) return;
    const target = opener?.isConnected && opener !== document.body
      ? opener
      : document.getElementById('workspace-title');
    target?.focus({ preventScroll: true });
  }
  function navigate(next: Destination): void {
    if (analysisBusy) return;
    if (next !== 'cleanup') dashboardCleanupIndex = null;
    startingTrend = null;
    invalidateInteraction();
    invalidateRefresh();
    view = next;
    text = '';
    if (ready && (next === 'overview' || next === 'explorer' || next === 'large'))
      void refresh(scope);
  }
  async function reviewDashboardCleanup(owner: IndexId): Promise<void> {
    if (owner !== indexId || busy || !ready || historical || scope !== 0 || view !== 'overview')
      return;
    applicationCleanup = null;
    dashboardCleanupIndex = owner;
    cleanupSection = 'candidates';
    navigate('cleanup');
    const interaction = interactionToken;
    await tick();
    if (interaction === interactionToken && cleanupSection === 'candidates')
      document.querySelector<HTMLElement>('.cleanup-rules')?.focus();
  }
  async function openSettings(): Promise<void> {
    if (analysisBusy || cleanupPreview || restoreReceipt !== null || showIssues || helpOpen) return;
    if (!paletteOpen && document.querySelector('dialog[open], [role="dialog"][aria-modal="true"]'))
      return;
    if (paletteOpen) closePalette(false);
    navigate('settings');
    const owner = interactionToken;
    await tick();
    if (owner === interactionToken && view === 'settings')
      document.getElementById('workspace-title')?.focus({ preventScroll: true });
  }
  async function reviewAgentPlans(id: string | null = null): Promise<void> {
    if (analysisBusy) return;
    cleanupSection = 'requests';
    requestedPlanId = id;
    navigate('cleanup');
    await tick();
    if (view !== 'cleanup' || cleanupSection !== 'requests') return;
    const heading = document.getElementById('plan-review-heading');
    heading?.focus({ preventScroll: true });
    heading?.scrollIntoView({ block: 'start', behavior: 'auto' });
  }
  async function focusFileSearch(): Promise<void> {
    if (!ready || indexId === null || analysisBusy) return;
    invalidateRefresh();
    const owner = invalidateInteraction(),
      expected = indexId;
    scope = 0;
    view = 'explorer';
    chartExpanded = false;
    details = null;
    void refresh(0);
    await tick();
    if (owner === interactionToken && expected === indexId && search) {
      search.focus();
      search.select();
    }
  }
  function runCommand(command: PaletteCommand): void {
    if (!paletteOpen || !commands.includes(command) || command.disabled || analysisBusy) return;
    const action = command.action;
    if (action.kind === 'help') {
      openHelp();
      return;
    }
    if (action.kind === 'navigate' && action.view === 'settings') {
      void openSettings();
      return;
    }
    closePalette(false);
    switch (action.kind) {
      case 'navigate':
      case 'chart': {
        const target = action.kind === 'chart' ? 'explorer' : action.view;
        navigate(target);
        if (action.kind === 'chart') {
          mapMode = action.view;
          explorerMap = true;
          chartExpanded = true;
        }
        const owner = interactionToken;
        void tick().then(() => {
          if (owner === interactionToken && view === target)
            document.getElementById('workspace-title')?.focus({ preventScroll: true });
        });
        return;
      }
      case 'search':
        void focusFileSearch();
        return;
      case 'choose':
        void choose();
        return;
      case 'saved':
        chartExpanded = false;
        if (!savedOpen) openSaved();
        return;
      case 'load':
        void loadWorkspace(action.reference);
        return;
      case 'scan':
        savedOpen = false;
        void start(action.path, { kind: 'favorite', reference: action.reference });
        return;
      default: {
        const unreachable: never = action;
        return unreachable;
      }
    }
  }
  function explore(ids: readonly number[], operation: SelectionOperation): boolean {
    const result = updateExploration(exploration, indexId, ids, operation);
    if (result.kind !== 'accepted') {
      error =
        result.kind === 'limit'
          ? 'Select up to 500 items for inspection.'
          : 'This item is unavailable for inspection. Refresh the analysis.';
      return false;
    }
    exploration = result.state;
    return true;
  }
  function clearExploration(): void {
    invalidateInteraction();
    exploration = emptyExploration(indexId);
    details = null;
  }
  function selectMany(
    ids: readonly number[],
    operation: SelectionOperation,
    expectedIndex: IndexId | null,
  ): boolean {
    if (expectedIndex !== indexId) return false;
    invalidateInteraction();
    if (!explore(ids, operation)) return false;
    details = null;
    return true;
  }
  function openTray(): void {
    advancedOpen = false;
    savedOpen = false;
    trayOpen = true;
  }
  function closeTray(): void {
    if (trayPreparing) return;
    trayOpen = false;
    void tick().then(() => {
      if (!trayOpen && document.activeElement === document.body)
        trayButton?.focus({ preventScroll: true });
    });
  }
  function removeTrayFile(id: number): void {
    if (busy) return;
    trayProblem = '';
    trayGroups = trayGroups.flatMap((group) => {
      if (!group.selection.includes(id)) return [group];
      const remaining = group.selection.filter((node) => node !== id);
      return remaining.length ? [{ ...group, selection: remaining }] : [];
    });
  }
  function addTrayFiles(
    source: TraySource,
    ids: readonly number[],
    owner: IndexId | null,
    reveal = true,
  ): boolean {
    if (owner === null || owner !== indexId || !ready || busy || historical !== null) return false;
    const next = addToTray(trayGroups, source, ids);
    if ('problem' in next) {
      report(next.problem);
      return false;
    }
    trayGroups = next.groups;
    trayProblem = '';
    if (reveal) openTray();
    return true;
  }
  function checkFile(id: number, checked: boolean, owner: IndexId | null): boolean {
    if (owner === null || owner !== indexId || busy || historical !== null) return false;
    if (checked) return addTrayFiles({ kind: 'manual' }, [id], owner, false);
    removeTrayFile(id);
    return true;
  }
  async function prepareTray(): Promise<void> {
    if (storageMode === 'ephemeral') {
      trayProblem = 'Cleanup requires durable storage.';
      return;
    }
    if (busy || historical !== null || !ready || indexId === null || !trayGroups.length) return;
    const index = indexId,
      groups = trayGroups,
      owner = ++trayGeneration;
    trayPreparing = true;
    trayProblem = '';
    trayCancelRequested = false;
    analysisBusy = true;
    const progress = new Channel<number>();
    progress.onmessage = (id) => {
      if (trayPreparing && owner === trayGeneration && index === indexId && !trayCancelRequested)
        trayPrepareId = id;
    };
    try {
      const plan = await invoke<CleanupPreview>('preview_cleanup_tray', {
        indexId: index,
        groups,
        progress,
      });
      if (!trayCancelRequested && index === indexId && groups === trayGroups) cleanupPreview = plan;
      else await invoke('discard_cleanup', { id: plan.id });
    } catch (problem) {
      if (!trayCancelRequested && index === indexId) trayProblem = String(problem);
    } finally {
      trayPreparing = false;
      trayPrepareId = null;
      analysisBusy = false;
    }
  }
  async function cancelTrayPreparation(): Promise<void> {
    if (trayPrepareId === null) return;
    const id = trayPrepareId;
    trayCancelRequested = true;
    trayPrepareId = null;
    try {
      await invoke('cancel_operation', { id });
    } catch (problem) {
      trayProblem = String(problem);
    }
  }
  let volume = $derived(volumes.find((v) => v.path === volumePath));
  const volumeSpace = $derived(volumeMeasurement(volume));
  const volumeAvailability = $derived(volumeCaller(volume));
  let exportBusy = $state(false);
  let graphicExport = $state.raw<{
    indexId: IndexId;
    context: GraphicContext;
    scene: GraphicScene;
  } | null>(null);
  function exportMap(capture: GraphicCapture): boolean {
    if (
      !ready ||
      busy ||
      indexId === null ||
      capture.indexId !== indexId ||
      capture.scope !== scope ||
      capture.cloud !== cloudFilter ||
      capture.searchIdentity !== mapSearchKey ||
      !isTauri()
    )
      return false;
    graphicExport = {
      indexId,
      scene: capture.scene,
      context: {
        scope: capture.scope,
        cloud: capture.cloud,
        highlight: reportSelection(mapSearch ?? {}, scope, 'files', true, false).filter,
        view: capture.view,
        include_paths: false,
      },
    };
    return true;
  }
  let busy = $derived(
    operation?.phase === 'scanning' ||
      liveBusy ||
      exportBusy ||
      analysisBusy ||
      agentOperation !== null ||
      restoreReceipt !== null,
  );
  let query = $derived<Query>(
    scopedFileQuery({
      scope,
      ranked: view === 'large',
      text,
      expression: searchExpression,
      ...(cloudFilter ? { cloud: cloudFilter } : {}),
      extension: withoutExtension ? '' : extension,
      without_extension: withoutExtension,
      min_size: view === 'large' ? minSizeBytes : 0,
      ...(before ? { modified_before: new Date(before).getTime() / 1000 } : {}),
      files_only: view === 'large' && largeKind === 'file',
      ...(view === 'large' ? { kind: largeKind } : {}),
      sort: sort === 'size' && view === 'explorer' && sizeMode === 'allocated' ? 'allocated' : sort,
    }),
  );
  const workspaceCapture = $derived<ViewSpec | null>(
    ready && indexedView
      ? {
          view: view === 'overview' ? 'overview' : view === 'large' ? 'large' : 'explorer',
          query: detachedQuery(query),
          scope: 'current_folder',
          representation:
            view === 'overview'
              ? mapMode
              : view === 'large'
                ? 'table'
                : explorerMap
                  ? mapMode
                  : fileRepresentation,
          metric: sizeMode === 'allocated' ? 'allocated' : 'logical',
          depth: mapDepth,
          color: mapColorMode,
        }
      : null,
  );
  const commands = $derived(
    paletteCommands(
      catalog.kind === 'ready' ? catalog.value : null,
      ready && !savedLoading,
      busy || !isTauri(),
    ),
  );
  const mapSearch = $derived<Query | null>(
    indexedView && (text || extension || withoutExtension || searchExpression.trim())
      ? {
          text,
          expression: searchExpression,
          extension: withoutExtension ? '' : extension,
          without_extension: withoutExtension,
          ...(cloudFilter ? { cloud: cloudFilter } : {}),
        }
      : null,
  );
  const mapSearchKey = $derived(JSON.stringify(mapSearch));
  const matchProblem = $derived(searchProblem?.key === mapSearchKey ? searchProblem.message : '');
  const searchState = $derived<'inactive' | 'loading' | 'ready' | 'failed'>(
    !mapSearch
      ? 'inactive'
      : matchProblem
        ? 'failed'
        : appliedSearchKey !== mapSearchKey
          ? 'loading'
          : !mapMetrics.length || mapMetrics.some((metric) => !metric.matches)
            ? 'failed'
            : 'ready',
  );
  const searchTotal = $derived.by(() => {
    const root =
      directory && searchState === 'ready'
        ? mapMetrics.find((metric) => metric.id === directory?.entry.id)?.matches
        : null;
    return root ? Number(root.own) + root.descendants : null;
  });
  $effect(() => {
    const key = mapSearchKey;
    const active = ready && indexedView;
    const analysis = indexId;
    const timer = setTimeout(() => {
      if (
        active &&
        ready &&
        analysis === indexId &&
        key === mapSearchKey &&
        appliedSearchKey !== key &&
        pendingSearchKey !== key &&
        navigationRefresh.request()
      )
        void refresh(scope);
    }, 150);
    return () => clearTimeout(timer);
  });
  const nodeProjection = $derived(
    storageNodes({
      directory: directory?.entry ?? null,
      children,
      branches,
      metrics: mapMetrics,
      allocated: sizeMode === 'allocated',
      filtered: cloudFilter !== null,
    }),
  );
  const mapQueryState = $derived(
    mapCloud !== cloudFilter
      ? cloudProblem
        ? 'failed'
        : 'loading'
      : nodeProjection === null
        ? 'failed'
        : 'ready',
  );
  const nodes = $derived(mapQueryState === 'ready' ? (nodeProjection ?? []) : []);
  function report(problem: unknown): void {
    error = problem instanceof Error ? problem.message : String(problem);
  }
  function entryPaint(entry: Entry): { fill: string; ink: string } {
    const metric = mapMetrics.find((m) => m.id === entry.id);
    return visualPaint(
      {
        id: entry.id,
        name: entry.name,
        value: sizeMode === 'allocated' ? entry.allocated : entry.logical,
        directory: entry.kind === 'directory',
        modified: entry.kind === 'directory' ? (metric?.latest_modified ?? null) : entry.modified,
      },
      mapColorMode,
      Math.max(1, ...nodes.map((node) => node.value)),
      Date.now() / 1000,
    );
  }
  function invalidateRefresh(): void {
    refreshToken += 1;
    pendingSearchKey = null;
    overviewQueries.cancel();
  }
  function invalidateInteraction(): number {
    mapNavigation = false;
    navigationRefresh.reset();
    detailQueries.cancel();
    return ++interactionToken;
  }
  function adoptIndex(value: number | null): void {
    const next = setIndexContext(value);
    if (next === indexId) return;
    indexId = next;
    dashboardCleanupIndex = null;
    liveObservation = null;
    invalidateInteraction();
    invalidateRefresh();
    scope = 0;
    exploration = emptyExploration(next);
    trayGroups = [];
    trayTarget = null;
    trayOpen = false;
    trayProblem = '';
    directory = null;
    details = null;
    children = { items: [], total: 0 };
    types = emptyFileTypes;
    indexSource = null;
    branches = [];
    advancedOpen = false;
    savedOpen = false;
    paletteOpen = false;
    appliedSearchKey = null;
    pendingSearchKey = null;
    searchProblem = null;
    mapCloud = null;
    mapMetrics = [];
    cloudProblem = '';
    cleanupPreview = null;
    cleanupNeedsRefresh = false;
    issues = [];
    showIssues = false;
    error = '';
    revision += 1;
  }
  async function refresh(id = scope, navigationOwner: number | null = null): Promise<void> {
    const token = ++refreshToken;
    const requestedCloud = cloudFilter;
    const requestedSearchKey = mapSearchKey;
    const requestedSearch = mapSearch;
    pendingSearchKey = requestedSearchKey;
    if (searchProblem?.key === requestedSearchKey) searchProblem = null;
    cloudProblem = '';
    const overviewRequest = overviewQueries.request({
      id,
      indexId,
      cloud: requestedCloud,
      search: requestedSearch,
    });
    try {
      const result = await overviewRequest.result;
      if (
        token !== refreshToken ||
        (navigationOwner !== null && navigationOwner !== interactionToken)
      )
        return;
      if (result === null || result.cloud !== requestedCloud) {
        if (mapCloud !== cloudFilter) cloudProblem = 'Map query was cancelled or superseded.';
        if (requestedSearch && requestedSearchKey === mapSearchKey)
          searchProblem = { key: requestedSearchKey, message: 'Search matches were cancelled.' };
        return;
      }
      directory = result.directory;
      indexSource = result.index_source;
      children = result.children;
      branches = result.branches ?? [];
      mapMetrics = result.map_metrics ?? [];
      types = result.types;
      mapCloud = result.cloud;
      appliedSearchKey = requestedSearchKey;
      scope = id;
      revision += 1;
    } catch (problem) {
      overviewRequest.cancel();
      if (
        token === refreshToken &&
        (navigationOwner === null || navigationOwner === interactionToken)
      ) {
        if (mapCloud !== cloudFilter) cloudProblem = 'Map query failed.';
        if (requestedSearchKey === mapSearchKey) {
          if (requestedSearch)
            searchProblem = { key: requestedSearchKey, message: String(problem) };
          report(problem);
        }
      }
    } finally {
      if (token === refreshToken) pendingSearchKey = null;
    }
  }
  async function observeLive(event: LiveObservation): Promise<void> {
    if (indexId !== event.before_index) throw new Error('Live analysis changed. Scan again.');
    const restoreFocus =
      fileWorkspace?.contains(document.activeElement) ||
      detailsPanel?.contains(document.activeElement);
    const previousScope = scope;
    scanRequest += 1;
    adoptIndex(event.index_id);
    const owner = interactionToken;
    operation = null;
    scanId = null;
    historical = null;
    ready = true;
    liveObservation = { entries: event.entries, measured_at: event.report.after.measured_at };
    let nextScope = 0;
    if (previousScope !== 0) {
      try {
        nextScope = await invoke<number>('live_directory', {
          id: event.id,
          beforeIndex: event.before_index,
          indexId: event.index_id,
          scope: previousScope,
        });
      } catch {
        /* A stopped session no longer retains its previous folder context. */
      }
    }
    if (indexId !== event.index_id || !ready) return;
    await refresh(owner === interactionToken ? nextScope : scope);
    await tick();
    if (
      restoreFocus &&
      indexId === event.index_id &&
      owner === interactionToken &&
      document.activeElement === document.body
    )
      fileWorkspace?.focus({ preventScroll: true });
  }
  function closeAdvanced(restore: boolean): void {
    const owner = interactionToken;
    advancedOpen = false;
    if (restore)
      void tick().then(() => {
        if (owner === interactionToken && document.activeElement === document.body)
          advancedButton?.focus({ preventScroll: true });
      });
  }
  function applyAdvanced(request: SearchDraftRequest): void {
    if (
      !ready ||
      !advancedOpen ||
      !indexedView ||
      indexId === null ||
      request.indexId !== indexId ||
      request.query !== query
    )
      return;
    invalidateRefresh();
    const owner = invalidateInteraction();
    searchExpression = request.expression;
    advancedOpen = false;
    void refresh(scope);
    void tick().then(() => {
      if (
        owner === interactionToken &&
        request.indexId === indexId &&
        indexedView &&
        document.activeElement === document.body
      )
        fileWorkspace?.focus({ preventScroll: true });
    });
  }
  async function exploreApplication(id: string): Promise<void> {
    if (indexId === null || busy || !ready) return;
    const owner = interactionToken,
      analysis = indexId,
      filters = query;
    const expression = `${searchExpression.trim()} app-id:${id}`.trim();
    try {
      const inspection = await invoke<import('./lib/types').SearchInspection>('inspect_search', {
        query: { ...filters, expression },
      });
      if (owner !== interactionToken || analysis !== indexId || filters !== query || busy || !ready)
        return;
      if (inspection.kind !== 'valid') {
        report(inspection.message);
        return;
      }
      invalidateRefresh();
      searchExpression = expression;
      advancedOpen = false;
      await showFileList();
    } catch (problem) {
      if (owner === interactionToken && analysis === indexId && filters === query) report(problem);
    }
  }
  function changeCloudFilter(next: CloudFilter | null): void {
    if (next === cloudFilter) return;
    cloudFilter = next;
    invalidateInteraction();
    invalidateRefresh();
    cloudProblem = '';
    if (ready) void refresh(scope);
  }
  async function select(id: number, operation: SelectionOperation = 'replace'): Promise<void> {
    const token = invalidateInteraction();
    if (id === -1) {
      view = 'explorer';
      return;
    }
    if (!explore([id], operation)) return;
    if (!explored.has(id)) {
      if (details?.entry.id === id) details = null;
      return;
    }
    if (operation === 'replace' && details?.entry.id !== id) details = null;
    try {
      const item = await detailQueries.request({ id, indexId }).result;
      if (item && token === interactionToken && ready) details = item;
    } catch (problem) {
      if (token === interactionToken) report(problem);
    }
  }
  async function activateChild(child: Entry, button: HTMLButtonElement): Promise<void> {
    let restore = document.activeElement === button;
    const token = interactionToken + 1;
    const moved = (event: FocusEvent): void => {
      if (event.target !== button && event.target !== document.body) restore = false;
    };
    document.addEventListener('focusin', moved);
    try {
      if (child.kind === 'directory') await open(child.id);
      else await select(child.id);
      await tick();
      if (
        restore &&
        token === interactionToken &&
        !button.isConnected &&
        document.activeElement === document.body
      ) {
        if (details) detailsPanel?.focus();
        else fileWorkspace?.focus();
      }
    } finally {
      document.removeEventListener('focusin', moved);
    }
  }
  async function open(
    id: number,
    pointerNavigation = false,
    destination: 'current' | 'explorer' = 'current',
  ): Promise<void> {
    const ownerIndex = indexId;
    const opener = document.activeElement;
    const token = invalidateInteraction();
    invalidateRefresh();
    if (id === -1) {
      view = 'explorer';
      return;
    }
    navigationRefresh.begin(token);
    mapNavigation = pointerNavigation;
    try {
      const item = await detailQueries.request({ id, indexId }).result;
      if (!item || token !== interactionToken || ownerIndex !== indexId || !ready) return;
      const folder = item.entry.kind === 'directory';
      const target = folder ? id : item.entry.parent;
      if (folder) {
        text = '';
        details = null;
        await refresh(id, token);
      } else {
        if (destination === 'explorer' && target !== null && target !== scope) {
          await refresh(target, token);
          if (token !== interactionToken || ownerIndex !== indexId || scope !== target) return;
        }
        if (!explored.has(id)) explore([id], 'replace');
        details = item;
      }
      if (
        destination === 'explorer' &&
        view === 'overview' &&
        token === interactionToken &&
        ownerIndex === indexId &&
        scope === target
      ) {
        const ownsFocus =
          document.activeElement === opener ||
          (opener !== null && !opener.isConnected && document.activeElement === document.body);
        explorerMap = false;
        fileRepresentation = 'table';
        view = 'explorer';
        await tick();
        if (
          ownsFocus &&
          token === interactionToken &&
          ownerIndex === indexId &&
          document.activeElement === document.body
        )
          (folder ? fileWorkspace : detailsPanel)?.focus({ preventScroll: true });
      }
    } catch (problem) {
      if (token === interactionToken) report(problem);
    } finally {
      if (navigationRefresh.finish(token) && ready) void refresh(scope);
    }
  }
  let pauseStatus = $state<ScanControlView>({ observed: null, activity: null, problem: null });

  async function start(path: string, source?: ScanSource): Promise<void> {
    if (!path || busy) return;
    const previous = {
      ready,
      indexId,
      scope,
      historical,
      trayGroups,
      trayTarget,
      trayOpen,
      operation,
      scanPath,
      details,
    };
    const owner = ++scanRequest;
    pauseStatus = { observed: null, activity: null, problem: null };
    scanId = null;
    trayGroups = [];
    trayTarget = null;
    trayOpen = false;
    cleanupPreview = null;
    invalidateRefresh();
    invalidateInteraction();
    ready = false;
    historical = null;
    directory = null;
    details = null;
    children = { items: [], total: 0 };
    types = emptyFileTypes;
    indexSource = null;
    error = '';
    scanPath = path;
    scope = 0;
    operation = {
      index_id: indexId,
      analyzed_at: null,
      previous: false,
      phase: 'scanning',
      entries: 0,
      files: 0,
      logical: 0,
      elapsed_ms: 0,
      errors: 0,
      method: '',
    };
    const channel = new Channel<Progress>();
    let lastRefresh = 0;
    channel.onmessage = (update) => {
      if (owner !== scanRequest) return;
      adoptIndex(update.index_id);
      operation = update;
      if (update.phase === 'scanning') {
        ready = true;
        if (update.elapsed_ms === 0 || update.elapsed_ms - lastRefresh >= 1000) {
          lastRefresh = update.elapsed_ms;
          if (navigationRefresh.request()) void refresh(scope);
        }
      }
      if (update.phase === 'failed') {
        invalidateInteraction();
        details = null;
        error = update.method;
        scanId = null;
      } else if (update.phase === 'complete' || update.phase === 'cancelled') {
        if (update.phase === 'complete' && update.entries > 0 && !update.previous) {
          guideDismissed = true;
          recentPaths = rememberPath(recentPaths, path);
          savePreferences();
        }
        ready = update.entries > 0;
        scanId = null;
        invalidateInteraction();
        details = null;
        if (ready) void refresh(scope);
        void invoke<Volume[]>('get_volumes')
          .then((value) => {
            volumes = value;
          })
          .catch(report);
      }
    };
    try {
      const request =
        source?.kind === 'favorite'
          ? { command: 'start_favorite_scan', target: { reference: source.reference } }
          : source?.kind === 'drop'
            ? { command: 'start_dropped_folder', target: { folder: source.folder } }
            : source?.kind === 'lan'
              ? { command: 'start_lan_scan', target: { request: source.request } }
              : { command: 'start_scan', target: { path } };
      const id = await invoke<number>(request.command, {
        ...request.target,
        options: {
          mode: scanMode,
          concurrency: scanConcurrency,
          profile: scanProfile,
          exclusions: excluded
            .split('\n')
            .map((line) => line.trim())
            .filter(Boolean),
        },
        progress: channel,
      });
      if (owner === scanRequest && operation?.phase === 'scanning') scanId = id;
    } catch (problem) {
      if (owner !== scanRequest) return;
      operation = null;
      if (indexId === previous.indexId) {
        ready = previous.ready;
        scope = previous.scope;
        historical = previous.historical;
        trayGroups = previous.trayGroups;
        trayTarget = previous.trayTarget;
        trayOpen = previous.trayOpen;
        scanPath = previous.scanPath;
        details = previous.details;
        operation = previous.operation;
        if (ready) void refresh(scope);
      }
      report(problem);
    }
  }
  async function choose(): Promise<void> {
    try {
      const folder = await invoke<string | null>('choose_folder');
      if (folder) await start(folder);
    } catch (problem) {
      report(problem);
    }
  }
  function dismissFolderDrop(): void {
    folderDropRequest += 1;
    folderDrop = { kind: 'idle' };
  }
  async function prepareFolderDrop(paths: string[]): Promise<void> {
    const owner = ++folderDropRequest;
    if (paths.length !== 1) {
      folderDrop = { kind: 'error', message: 'Drop one folder at a time.' };
      return;
    }
    folderDrop = { kind: 'checking' };
    try {
      const folder = await invoke<ScanFolder>('prepare_dropped_folder', { path: paths[0] });
      if (owner === folderDropRequest) folderDrop = { kind: 'ready', folder };
    } catch (problem) {
      if (owner === folderDropRequest) folderDrop = { kind: 'error', message: String(problem) };
    }
  }
  function scanDroppedFolder(): void {
    if (busy || folderDrop.kind !== 'ready') return;
    const { folder } = folderDrop;
    dismissFolderDrop();
    if (!indexedView) navigate('overview');
    void start(folder.path, { kind: 'drop', folder });
  }
  async function clearAnalysis(): Promise<void> {
    if (busy) return;
    analysisBusy = true;
    invalidateRefresh();
    invalidateInteraction();
    try {
      await invoke('clear_current_analysis');
      scanRequest += 1;
      adoptIndex(null);
      ready = false;
      historical = null;
      operation = null;
      scanId = null;
      scanPath = '';
      scope = 0;
      directory = details = null;
      children = { items: [], total: 0 };
      types = emptyFileTypes;
      indexSource = null;
      trayGroups = [];
      trayTarget = null;
      trayOpen = false;
      cleanupPreview = null;
      cleanupNeedsRefresh = false;
      issues = [];
      showIssues = false;
      error = '';
      revision += 1;
    } catch (problem) {
      report(problem);
    } finally {
      analysisBusy = false;
    }
  }
  async function loadSnapshot(snapshot: Snapshot, loadedIndex: number): Promise<void> {
    scanRequest += 1;
    adoptIndex(loadedIndex);
    cleanupPreview = null;
    invalidateRefresh();
    invalidateInteraction();
    details = null;
    operation = null;
    historical = snapshot;
    scanPath = snapshot.root;
    scope = 0;
    text = '';
    ready = true;
    await refresh(0);
    view = 'overview';
  }
  async function cancel(): Promise<void> {
    if (scanId !== null)
      try {
        await invoke('cancel_operation', { id: scanId });
      } catch (problem) {
        report(problem);
      }
  }
  async function reveal(id: number): Promise<void> {
    try {
      await invokeIndexed('reveal_item', { id });
    } catch (problem) {
      report(problem);
    }
  }
  async function copy(id: number): Promise<void> {
    const expectedIndex = indexId,
      token = invalidateInteraction();
    try {
      const item =
        details?.entry.id === id ? details : await detailQueries.request({ id, indexId }).result;
      if (!item || token !== interactionToken || expectedIndex !== indexId || !ready) return;
      if (!item.path_exact) {
        error = 'This path contains non-Unicode characters and cannot be copied as text.';
        return;
      }
      await navigator.clipboard.writeText(item.path);
    } catch (problem) {
      if (token === interactionToken && expectedIndex === indexId) report(problem);
    }
  }
  async function showFileList(representation: 'table' | 'grid' = 'table'): Promise<void> {
    const token = invalidateInteraction();
    explorerMap = false;
    fileRepresentation = representation;
    view = 'explorer';
    await tick();
    if (
      token === interactionToken &&
      view === 'explorer' &&
      !explorerMap &&
      fileRepresentation === representation
    )
      fileWorkspace?.focus();
  }
  async function showExplorerMap(): Promise<void> {
    const token = invalidateInteraction();
    explorerMap = true;
    await tick();
    if (token === interactionToken && view === 'explorer' && explorerMap)
      fileWorkspace?.focus();
  }
  async function mapCommand(command: MapCommand, expectedIndex: IndexId): Promise<void> {
    if (expectedIndex !== indexId || !ready) return;
    switch (command.kind) {
      case 'inspect':
        await select(command.id);
        return;
      case 'open':
        await open(command.id, true);
        return;
      case 'reveal':
        await reveal(command.id);
        return;
      case 'copy':
        await copy(command.id);
        return;
      case 'list':
        await showFileList();
        return;
      default: {
        const unreachable: never = command;
        return unreachable;
      }
    }
  }
  async function inspectIssues(): Promise<void> {
    try {
      issues = await invokeIndexed<Issue[]>('get_issues');
      showIssues = true;
    } catch (problem) {
      report(problem);
    }
  }
  onMount(() => {
    let mounted = true;
    if (isTauri()) {
      void invoke<'installed' | 'portable' | 'ephemeral'>('storage_mode')
        .then((mode) => {
          if (mounted) storageMode = mode;
        })
        .catch(report);
      const owner = folderDropRequest;
      void invoke<ScanFolder | null>('take_explorer_folder')
        .then((folder) => {
          if (mounted && owner === folderDropRequest && folder)
            folderDrop = { kind: 'ready', folder };
        })
        .catch((problem) => {
          if (mounted && owner === folderDropRequest)
            folderDrop = { kind: 'error', message: String(problem) };
        });
    }
    const dropEvents = isTauri()
      ? getCurrentWebview()
          .onDragDropEvent(({ payload }) => {
            if (!mounted) return;
            if (payload.type === 'enter') draggingFolder = true;
            if (payload.type === 'leave' || payload.type === 'drop') draggingFolder = false;
            if (payload.type === 'drop') void prepareFolderDrop(payload.paths);
          })
          .catch(report)
      : null;
    void loadWorkspaces();
    const growthEvents = isTauri()
      ? listen<number>('scheduled-growth-alert', ({ payload }) => {
          if (mounted && Number.isSafeInteger(payload) && payload > 0) growthNotice = payload;
        }).catch(() => null)
      : null;
    const scheduledCleanupEvents = isTauri()
      ? listen<number>('scheduled-cleanup-ready', ({ payload }) => {
          if (mounted && Number.isSafeInteger(payload) && payload > 0) scheduledCleanupNotice = payload;
        }).catch(() => null)
      : null;
    const agentEvents = isTauri()
      ? listen<unknown>('agent-operation', ({ payload }) => {
          if (
            !mounted ||
            !payload ||
            typeof payload !== 'object' ||
            !('id' in payload) ||
            typeof payload.id !== 'number' ||
            !Number.isSafeInteger(payload.id) ||
            payload.id <= 0 ||
            !('phase' in payload)
          )
            return;
          if (payload.phase === 'started') {
            agentOperation = payload.id;
            agentNotice =
              'An approved agent operation is running. Review its plan for actual outcomes.';
            if ('index_id' in payload && payload.index_id === indexId && indexId !== null) {
              scanRequest += 1;
              adoptIndex(null);
              ready = false;
              historical = null;
              operation = null;
              scanId = null;
            }
          } else if (
            payload.phase === 'progress' &&
            agentOperation === payload.id &&
            'progress' in payload
          ) {
            const progress = readPlanProgress(payload.progress);
            if (progress?.kind === 'copy') {
              const stage =
                progress.stage === 'copying'
                  ? 'Copying'
                  : progress.stage === 'readback'
                    ? 'Verifying destination'
                    : 'Rechecking source';
              agentNotice = `File #${progress.node} · ${stage} · ${BigInt(progress.bytes).toLocaleString()} of ${BigInt(progress.total).toLocaleString()} bytes`;
            } else if (progress?.kind === 'recycling') {
              agentNotice = `Approved recycling · ${progress.processed.toLocaleString()} files processed. Review the final recorded outcomes.`;
            }
          } else if (payload.phase === 'finished' && agentOperation === payload.id) {
            agentOperation = null;
            agentNotice =
              'Agent operation finished running. Review its result and scan again before using file measurements.';
          }
        }).catch(report)
      : null;
    try {
      const value: unknown = JSON.parse(localStorage.getItem('voldiq-preferences') ?? '{}');
      if (value && typeof value === 'object') {
        if ('excluded' in value && typeof value.excluded === 'string') excluded = value.excluded;
        if ('theme' in value && (value.theme === 'light' || value.theme === 'dark'))
          theme = value.theme;
        if ('navigationExpanded' in value && typeof value.navigationExpanded === 'boolean')
          expanded = value.navigationExpanded;
        if ('sizeMode' in value && (value.sizeMode === 'logical' || value.sizeMode === 'allocated'))
          sizeMode = value.sizeMode;
        if ('storageUnits' in value) {
          storageUnits = readStorageUnits(value.storageUnits);
          setStorageUnits(storageUnits);
        }
        if ('reduceMotion' in value && typeof value.reduceMotion === 'boolean')
          reduceMotion = value.reduceMotion;
        if ('defaultDrive' in value && typeof value.defaultDrive === 'string')
          defaultDrive = volumePath = value.defaultDrive;
        if ('reviewWeights' in value)
          reviewWeights = readReviewWeights(value.reviewWeights) ?? defaultReviewWeights;
        if ('recentPaths' in value) recentPaths = readRecentPaths(value.recentPaths);
        guideDismissed =
          ('guideDismissed' in value && value.guideDismissed === true) || recentPaths.length > 0;
        if ('scanProfile' in value) scanProfile = parseScanProfile(value.scanProfile) ?? 'auto';
        if ('scanMode' in value && (value.scanMode === 'auto' || value.scanMode === 'directory'))
          scanMode = value.scanMode;
        if (
          'scanConcurrency' in value &&
          (value.scanConcurrency === 'auto' ||
            (typeof value.scanConcurrency === 'number' &&
              Number.isInteger(value.scanConcurrency) &&
              value.scanConcurrency >= 1 &&
              value.scanConcurrency <= 8))
        )
          scanConcurrency = value.scanConcurrency;
      }
    } catch {
      error = 'Saved preferences could not be read. Defaults restored.';
    }
    themeReady = true;
    if (isTauri())
      void invoke<Volume[]>('get_volumes')
        .then((value) => {
          volumes = value;
          if (!volumes.some((v) => v.path === volumePath))
            volumePath = value.find((v) => v.accessible)?.path ?? '';
        })
        .catch(report);
    const keyboard = (event: KeyboardEvent): void => {
      if (exportBusy) return;
      if (
        !event.defaultPrevented && !event.isComposing && !event.repeat &&
        !event.ctrlKey && !event.altKey && !event.metaKey && !event.shiftKey && event.key === 'F1'
      ) {
        event.preventDefault();
        openHelp();
        return;
      }
      if (
        !event.defaultPrevented &&
        !event.isComposing &&
        !event.repeat &&
        event.ctrlKey &&
        !event.altKey &&
        !event.metaKey &&
        !event.shiftKey
      ) {
        if (event.key.toLowerCase() === 'k') {
          event.preventDefault();
          openPalette();
        } else if (event.key === ',') {
          event.preventDefault();
          void openSettings();
        }
      }
      if (event.key === 'Escape') {
        if (savedOpen) {
          event.preventDefault();
          closeSaved();
          return;
        }
        if (chartFocused) {
          event.preventDefault();
          chartExpanded = false;
          return;
        }
        invalidateInteraction();
        showIssues = false;
        details = null;
        if (view === 'overview' || view === 'explorer' || view === 'large')
          exploration = emptyExploration(indexId);
      }
    };
    window.addEventListener('keydown', keyboard);
    return () => {
      mounted = false;
      folderDropRequest += 1;
      if (dropEvents) void dropEvents.then((unlisten) => unlisten?.()).catch(report);
      catalogEpoch += 1;
      workspaceLoadToken += 1;
      if (agentEvents) void agentEvents.then((unlisten) => unlisten?.());
      if (growthEvents) void growthEvents.then((unlisten) => unlisten?.());
      if (scheduledCleanupEvents) void scheduledCleanupEvents.then((unlisten) => unlisten?.());
      invalidateInteraction();
      invalidateRefresh();
      window.removeEventListener('keydown', keyboard);
    };
  });
  $effect(() => {
    const selected = theme;
    document.documentElement.dataset.theme = selected;
    if (themeReady && isTauri()) {
      windowThemeUpdate = windowThemeUpdate
        .then(() => getCurrentWindow().setTheme(selected))
        .catch(report);
    }
  });
  $effect(() => {
    document.documentElement.dataset.motion = reduceMotion ? 'reduced' : 'normal';
  });
  function chooseStorageUnits(value: StorageUnits): void {
    storageUnits = value;
    setStorageUnits(value);
    savePreferences();
  }

  function savePreferences(): void {
    try {
      localStorage.setItem(
        'voldiq-preferences',
        JSON.stringify({
          excluded,
          theme,
          navigationExpanded: expanded,
          sizeMode,
          storageUnits,
          reduceMotion,
          defaultDrive,
          scanMode,
          scanConcurrency,
          scanProfile,
          reviewWeights,
          recentPaths,
          guideDismissed,
        }),
      );
    } catch (problem) {
      report(problem);
    }
  }
</script>

<div class="app-shell" class:expanded>
  <aside class="navigation">
    <div class="brand">
      <BrandMark size={expanded ? 40 : 32} />{#if expanded}<div>
          <strong>Voldiq</strong><small>Disk space analyzer</small>
        </div>{/if}
    </div>
    <button
      class="navigation-search"
      onclick={openPalette}
      disabled={analysisBusy}
      aria-haspopup="dialog"
      aria-keyshortcuts="Control+K"
      title="Commands · Ctrl+K"
      aria-label="Open command palette"
      ><Icon name="search" />{#if expanded}<span>Commands</span><kbd>Ctrl K</kbd
        >{/if}</button
    >
    <div class="nav-scroll">
      <nav aria-label="Main navigation">
        {#each navigationGroups as group (group.label)}
          <div class="navigation-group" role="group" aria-label={group.label}>
            {#if expanded}<span class="navigation-group-label" aria-hidden="true">{group.label}</span>{/if}
            {#each group.items as item (item.id)}
              <button
                class:active={view === item.id}
                title={item.label}
                disabled={analysisBusy}
                aria-label={item.label}
                aria-current={view === item.id ? 'page' : undefined}
                onclick={() => navigate(item.id)}
              >
                <Icon name={item.icon} size={20} />
                {#if expanded}<span>{item.label}</span>{/if}
              </button>
            {/each}
          </div>
        {/each}
      </nav>
      {#if expanded && volume?.accessible}<div class="drive-summary">
          <span><Icon name="disk" />{volume.name || volume.path}</span
          >{#if volumeSpace && Number(volumeSpace.total) > 0}<progress
              aria-label="Drive space used"
              value={Number(volumeSpace.used)}
              max={Number(volumeSpace.total)}
            ></progress><small
              >{bytes(Number(volumeSpace.used))} of {bytes(Number(volumeSpace.total))} used</small
            >
            <small>{bytes(Number(volumeSpace.free))} free</small>{:else}<small
              >Volume usage unavailable</small
            >{/if}
          {#if volumeAvailability}<small
              >{bytes(Number(volumeAvailability.available))} available to you</small
            >{/if}
        </div>{/if}
    </div>
    <div class="nav-bottom">
      <button
        class:active={view === 'settings'}
        class="nav-settings"
        title="Settings (Ctrl+,)"
        disabled={analysisBusy}
        aria-label="Settings"
        aria-keyshortcuts="Control+,"
        aria-current={view === 'settings' ? 'page' : undefined}
        onclick={() => void openSettings()}
        ><Icon name="settings" size={20} />{#if expanded}<span>Settings</span>{/if}</button
      >
      <button
        class="nav-collapse"
        title={expanded ? 'Collapse sidebar' : 'Expand sidebar'}
        aria-label={expanded ? 'Collapse sidebar' : 'Expand sidebar'}
        aria-expanded={expanded}
        onclick={() => {
          expanded = !expanded;
          savePreferences();
        }}
        ><Icon name={expanded ? 'collapse' : 'expand'} /></button
      >
    </div>
  </aside>
  <div class="workspace" class:overview-shell={view === 'overview'} class:chart-expanded={chartFocused} class:explorer-map-shell={visualExplorer}>
    <header class="toolbar">
      {#if indexedView || (view === 'cleanup' && cleanupSection === 'windows')}<div
          class="toolbar-location"
        >
          <label class="drive-select"
            ><Icon name="disk" /><select
              aria-label="Select drive"
              bind:value={volumePath}
              disabled={busy}
              ><option value="" disabled>Select a drive</option>{#each volumes as drive}<option
                  value={drive.path}
                  disabled={!drive.accessible}
                  >{drive.name || 'Local disk'} ({drive.path}) · {drive.filesystem}</option
                >{/each}</select
            ><span class="drive-select-arrow"><Icon name="chevron-down" size={14} /></span></label
          >{#if !chartFocused && operation?.phase !== 'scanning' && indexedView && (ready || view !== 'overview')}<button
              class="toolbar-choose"
              onclick={choose}
              disabled={busy || !isTauri()}><Icon name="folder" />Choose folder</button
            >
            {#if recentPaths.length}
              <select
                class="recent-select"
                aria-label="Recently analyzed paths"
                disabled={busy || !isTauri()}
                onchange={(event) => {
                  const path = event.currentTarget.value;
                  event.currentTarget.value = '';
                  void start(path);
                }}
              >
                <option value="">Recent</option>
                {#each recentPaths as path}<option value={path}>{path}</option>{/each}
              </select>
            {/if}{/if}
        </div>{/if}
      {#if indexedView && ready}<div class="toolbar-search">
          <div class="search">
            <Icon name="search" /><input
              bind:this={search}
              bind:value={text}
              placeholder="Search files and folders"
              aria-label="Search files and folders"
              disabled={!ready ||
                view === 'settings' ||
                view === 'duplicates' ||
                view === 'cleanup' ||
                view === 'history' ||
                view === 'developer'}
            />
          </div>
          <button
            class="advanced-toggle"
            bind:this={advancedButton}
            disabled={trayPreparing ||
              !ready ||
              indexId === null ||
              !['overview', 'explorer', 'large'].includes(view)}
            aria-expanded={advancedOpen}
            aria-controls="advanced-query-editor"
            aria-pressed={Boolean(searchExpression.trim())}
            onclick={() => {
              advancedOpen = !advancedOpen;
              if (advancedOpen) {
                savedOpen = false;
                trayOpen = false;
              }
            }}
            >Advanced{#if searchExpression.trim()}
              · On{/if}</button
          >
        </div>{/if}
      <div class="toolbar-actions">
        <button
          bind:this={savedButton}
          aria-expanded={savedOpen}
          aria-controls="saved-workspaces-panel"
          disabled={trayPreparing}
          onclick={openSaved}><Icon name="bookmark" size={16} />Saved</button
        >
        <button
          bind:this={trayButton}
          class="toolbar-tray"
          aria-expanded={trayOpen}
          aria-controls="cleanup-review-tray"
          disabled={trayPreparing}
          onclick={() => {
            if (trayOpen) closeTray();
            else openTray();
          }}
        >
          <Icon name="list" size={16} />Review tray{#if selection.size}<span class="tray-count"
              >{selection.size.toLocaleString()}</span
            >{/if}
        </button>
      </div>
    </header>
    {#if draggingFolder || folderDrop.kind !== 'idle'}
      <div class="folder-drop">
        <div role="status" class="folder-drop-status">
          <Icon name="folder" size={17} />
          {#if draggingFolder}<span>Drop one folder to prepare a scan.</span>
          {:else if folderDrop.kind === 'checking'}<span>Checking folder…</span>
          {:else if folderDrop.kind === 'ready'}
            <span title={folderDrop.folder.path}>{folderDrop.folder.path}</span>
          {:else if folderDrop.kind === 'error'}<span>{folderDrop.message}</span>{/if}
        </div>
        {#if !draggingFolder}
          {#if folderDrop.kind === 'ready'}
            <button class="primary" disabled={busy} onclick={scanDroppedFolder}>Scan folder</button>
          {/if}
          <button class="quiet-action" onclick={dismissFolderDrop}>Dismiss</button>
        {/if}
      </div>
    {/if}
    {#if savedOpen}<div id="saved-workspaces-panel">
        <SavedWorkspaces
          {catalog}
          capture={workspaceCapture}
          {indexId}
          folder={scope}
          path={directory?.path ?? ''}
          disabled={busy}
          canLoad={ready && !analysisBusy && !savedLoading}
          onadopt={adoptWorkspaces}
          onreload={() => void loadWorkspaces()}
          onload={(reference) => void loadWorkspace(reference)}
          onscan={(reference, path) => {
            savedOpen = false;
            void start(path, { kind: 'favorite', reference });
          }}
          onclose={closeSaved}
        />
      </div>{/if}
    {#if advancedOpen && ['overview', 'explorer', 'large'].includes(view)}<div
        id="advanced-query-editor"
      >
        <AdvancedSearch
          value={searchExpression}
          {query}
          {indexId}
          disabled={!ready || indexId === null}
          onapply={applyAdvanced}
          onclose={closeAdvanced}
        />
      </div>
    {:else if searchExpression.trim() && ['overview', 'explorer', 'large'].includes(view)}<div
        class="applied-query-bar"
      >
        <code title={searchExpression}>Expression: {searchExpression}</code><button
          disabled={!ready || indexId === null}
          onclick={() => {
            invalidateInteraction();
            searchExpression = '';
          }}>Clear expression</button
        >
      </div>{/if}
    <main
      class:file-view={ready && (view === 'explorer' || view === 'large')}
      class:visual-explorer={visualExplorer}
    >
      <div class="page-heading" class:overview-heading={view === 'overview'} class:overview-indexed={view === 'overview' && ready}>
        <div class="workspace-location">
          <h1 id="workspace-title" tabindex="-1" class:sr-only={chartFocused}>
            {view === 'overview'
              ? 'Storage overview'
              : view === 'explorer'
                ? 'Explorer'
                : view === 'large'
                  ? 'Large files'
                  : view === 'duplicates'
                    ? 'Duplicates'
                    : view === 'cleanup'
                      ? 'Cleanup & operations'
                      : view === 'developer'
                        ? 'Developer storage'
                        : view === 'history'
                          ? 'History'
                          : 'Settings'}
          </h1>
          {#if view !== 'settings' && view !== 'history' && scanPath}
            <div class="page-context">
              {#if indexedView && ready && directory && scope !== 0}
                <nav class="breadcrumbs" aria-label="Current folder">
                  <button title="Scan root" onclick={(event) => open(0, event.detail > 0)}
                    >{scanPath}</button
                  >
                  {#each directory.ancestors.filter((entry) => entry.id !== 0) as ancestor (ancestor.id)}
                    <Icon name="expand" size={12} />
                    <button onclick={(event) => open(ancestor.id, event.detail > 0)}
                      >{ancestor.name}</button
                    >
                  {/each}
                  <Icon name="expand" size={12} /><span>{directory.entry.name}</span>
                </nav>
              {:else}
                <span class="page-path">{scanPath}</span>
              {/if}
              {#if historical}<span>Snapshot · {date(historical.captured)}</span>{/if}
              {#if indexedView && directory?.entry.incomplete}
                <span class="coverage-state" title="Some entries are outside the indexed coverage.">
                  {operation?.phase === 'scanning' ? 'Partial results' : 'Incomplete coverage'}
                </span>
              {/if}
              {#if quietScan && !directory?.entry.incomplete && indexSource?.observation?.complete}
                <span class="indexed-state" title={`Measured ${date(indexSource.observation.completed_at)}`}>
                  Scan complete
                </span>
              {/if}
            </div>
          {/if}
        </div>
        <div class="page-actions">
          {#if ready && historical === null && indexId !== null}
            <LiveControl
              {indexId}
              path={scanPath}
              disabled={busy}
              hideIdle={!indexedView || operation?.phase === 'scanning' || chartFocused}
              concurrency={scanConcurrency}
              profile={scanProfile}
              onbusy={(value) => {
                liveBusy = value;
              }}
              onobserved={observeLive}
            />
          {/if}
          {#if !chartFocused && indexedView && operation?.phase !== 'scanning'}
            {#if ready && indexId !== null && directory}
              <FolderBudget
                {indexId}
                id={details?.entry.kind === 'directory' ? details.entry.id : scope}
                path={details?.entry.kind === 'directory' ? details.path : directory.path}
                sourceKey={`${operation?.phase ?? 'saved'}:${operation?.analyzed_at ?? liveObservation?.measured_at ?? historical?.captured ?? 'undated'}`}
                disabled={busy || historical !== null}
              />
            {:else if view !== 'overview'}<ScanProfileSelect
                bind:profile={scanProfile}
                disabled={busy}
                compact
                onchange={savePreferences}
              />{/if}
          {/if}
          {#if graphicExport}<GraphicExport
              indexId={graphicExport.indexId}
              context={graphicExport.context}
              scene={graphicExport.scene}
              onclose={() => {
                graphicExport = null;
              }}
              onbusy={(value) => {
                exportBusy = value;
              }}
            />{/if}
          {#if !chartFocused && operation?.phase !== 'scanning' && indexedView && ready && indexId !== null}{#key indexId}<ReportExport
                {indexId}
                {scope}
                root={scanPath}
                folder={directory?.entry.id === scope
                  ? directory.path
                  : scope === 0
                    ? scanPath
                    : 'Current folder'}
                {query}
                disabled={busy || !indexedView || !isTauri()}
                onbusy={(value) => {
                  exportBusy = value;
                }}
              />{/key}{/if}
          {#if !chartFocused && operation?.phase !== 'scanning' && indexedView && (ready || view !== 'overview')}<button
              class:primary={!ready}
              onclick={() => start(scanPath || volumePath)}
              disabled={!isTauri() || busy || !(scanPath || volumePath)}
              ><Icon name="scan" />{ready ? 'Rescan' : 'Scan drive'}</button
            >{/if}
        </div>
        {#if view === 'overview' && isTauri() && storageMode !== null && storageMode !== 'ephemeral'}
          <SharedScans blocked={busy} onbusy={(value) => (analysisBusy = value)} onload={loadSnapshot} />
        {/if}
      </div>
      {#if error}<div class="error" role="alert">
          <Icon name="warning" /><span>{error}</span><button
            aria-label="Dismiss error"
            onclick={() => {
              error = '';
            }}><Icon name="close" /></button
          >
        </div>{/if}
      {#if growthNotice !== null}<div class="scan-status" role="status">
          <span>Scheduled scan detected storage growth · Snapshot #{growthNotice}</span>
          <button disabled={analysisBusy} onclick={openScheduledScans}>Review scheduled scans</button>
          <button onclick={() => { growthNotice = null; }}>Dismiss</button>
        </div>{/if}
      {#if scheduledCleanupNotice !== null}<div class="scan-status" role="status">
          <span>Scheduled cleanup ready for review · Snapshot #{scheduledCleanupNotice}</span>
          <button disabled={analysisBusy} onclick={openScheduledScans}>Review scheduled scans</button>
          <button onclick={() => { scheduledCleanupNotice = null; }}>Dismiss</button>
        </div>{/if}
      {#if agentNotice}<div class="scan-status" role="status">
          <span>{agentNotice}</span>
          <button disabled={analysisBusy} onclick={() => void reviewAgentPlans()}
            >Review agent plans</button
          >
          {#if agentOperation !== null}<button
              onclick={() => {
                if (agentOperation !== null)
                  void invoke('cancel_operation', { id: agentOperation }).catch(report);
              }}>Request stop</button
            >
          {:else}<button
              onclick={() => {
                agentNotice = '';
              }}>Dismiss</button
            >{/if}
        </div>{/if}
      {#if operation && !quietScan && !liveBusy && !liveObservation && (operation.phase === 'scanning' || (view !== 'settings' && view !== 'duplicates' && view !== 'history'))}<div
          class="scan-status"
          class:explorer-scan-status={visualExplorer}
          aria-live="polite"
        >
          <span
            class:working={operation.phase === 'scanning' &&
              pauseStatus.observed !== 'paused' &&
              !pauseStatus.problem &&
              pauseStatus.observed !== 'finished'}
            class="status-dot"
          ></span><span
            >{operation.phase === 'scanning'
              ? pauseStatus.problem
                ? 'Scan active · pause state unavailable'
                : pauseStatus.activity === 'resume'
                  ? 'Resuming…'
                  : pauseStatus.observed === 'paused'
                    ? 'Paused'
                    : pauseStatus.observed === 'pause_requested' || pauseStatus.activity === 'pause'
                      ? 'Pausing…'
                      : pauseStatus.observed === 'finished'
                        ? 'Finishing…'
                        : operation.previous
                          ? 'Refreshing · previous results'
                          : 'Scanning'
              : operation.phase === 'complete'
                ? 'Scan complete'
                : operation.phase === 'cancelled'
                  ? operation.entries === 0
                    ? 'Cancelled'
                    : operation.previous
                      ? 'Cancelled · previous results'
                      : 'Cancelled · partial results'
                  : 'Scan failed'}</span
          ><span
            >{operation.files.toLocaleString()} files · {bytes(operation.logical)} logical · {(
              operation.elapsed_ms / 1000
            ).toFixed(1)} s</span
          >{#if operation.phase === 'scanning' && !operation.previous && operation.method}<span
              >{operation.method}</span
            >{/if}{#if operation.activity_unavailable}<span>Scan activity unavailable</span
            >{/if}{#if operation.phase === 'scanning' && pauseStatus.observed === 'paused' && pauseStatus.activity !== 'resume'}<span
              >Last reported progress</span
            >{/if}{#if operation.errors > 0}<button class="quiet-action" onclick={inspectIssues}
              >{operation.errors} access issues</button
            >{/if}{#if operation.phase === 'scanning'}<ScanPauseControl
                id={scanId}
                onstate={(state) => {
                  pauseStatus = state;
                }}
              /><button class="quiet-action" onclick={cancel} disabled={scanId === null}
              >Cancel scan</button
            >{/if}{#if operation.analyzed_at !== null}<time
              datetime={new Date(operation.analyzed_at * 1000).toISOString()}
              title="Analysis date">{date(operation.analyzed_at)}</time
            >{/if}
        </div>{/if}

      {#if view === 'settings'}
        <section class="settings-panel">
          <section aria-labelledby="appearance-heading">
            <h2 id="appearance-heading">Appearance</h2>
            <div class="settings-row">
              <span id="theme-label">Theme</span>
              <div class="theme-choices appearance-themes" role="group" aria-labelledby="theme-label">
                <label
                  ><input
                    type="radio"
                    name="theme"
                    value="light"
                    checked={theme === 'light'}
                    onchange={() => {
                      theme = 'light';
                      savePreferences();
                    }}
                  /><span>Light</span></label
                >
                <label
                  ><input
                    type="radio"
                    name="theme"
                    value="dark"
                    checked={theme === 'dark'}
                    onchange={() => {
                      theme = 'dark';
                      savePreferences();
                    }}
                  /><span>Dark</span></label
                >
              </div>
            </div>
            <div class="settings-row">
              <span id="storage-units-label">Storage units</span>
              <div class="theme-choices" role="group" aria-labelledby="storage-units-label">
                <label>
                  <input
                    type="radio"
                    name="storage-units"
                    value="binary"
                    checked={storageUnits === 'binary'}
                    onchange={() => chooseStorageUnits('binary')}
                  />
                  <span>Binary · GiB</span>
                </label>
                <label>
                  <input
                    type="radio"
                    name="storage-units"
                    value="decimal"
                    checked={storageUnits === 'decimal'}
                    onchange={() => chooseStorageUnits('decimal')}
                  />
                  <span>Decimal · GB</span>
                </label>
              </div>
            </div>
            <label
              >Treemap size metric<select bind:value={sizeMode} onchange={savePreferences}
                ><option value="logical">Logical size</option><option value="allocated"
                  >Unique physical allocation</option
                ></select
              ></label
            ><label class="check"
              ><span>Reduce motion</span><input
                type="checkbox"
                bind:checked={reduceMotion}
                onchange={savePreferences}
              /></label
            >
          </section>
          <WindowSettings />
          <ProtectedFolders />
          <WindowsUpdates />
          <LocalNetwork
            {volumes}
            scanBusy={busy}
            onscan={(path, request) => start(path, { kind: 'lan', request })}
          />
          {#await import('./components/CloudAccounts.svelte')}
            <p role="status">Opening cloud accounts…</p>
          {:then { default: CloudAccounts }}
            <CloudAccounts />
          {:catch}
            <p role="alert">Could not open cloud accounts. Reopen Voldiq to try again.</p>
          {/await}
          <section aria-labelledby="settings-help-heading">
            <h2 id="settings-help-heading">Help</h2>
            <div class="settings-action">
              <button onclick={openHelp} aria-haspopup="dialog" aria-keyshortcuts="F1">
                <Icon name="help" />Help & shortcuts
              </button>
            </div>
          </section>
          <section aria-labelledby="scanning-heading">
            <h2 id="scanning-heading">Scanning</h2>
            <ScanProfileSelect
              bind:profile={scanProfile}
              disabled={busy}
              onchange={savePreferences}
            />
            <label
              >Scan mode<select bind:value={scanMode} onchange={savePreferences} disabled={busy}>
                <option value="auto">Automatic</option><option value="directory"
                  >Directory enumeration</option
                >
              </select></label
            >
            <label
              >Concurrency limit<select
                bind:value={scanConcurrency}
                onchange={savePreferences}
                disabled={busy}
              >
                <option value="auto">Automatic</option>
                {#each [1, 2, 3, 4, 5, 6, 7, 8] as workers}<option value={workers}>{workers}</option
                  >{/each}
              </select></label
            >
            <label
              >Default drive<select bind:value={defaultDrive} onchange={savePreferences}
                ><option value="">First available</option>{#each volumes as drive}<option
                    value={drive.path}
                    disabled={!drive.accessible}>{drive.path} {drive.name}</option
                  >{/each}</select
              ></label
            ><label
              ><span>Excluded paths<small>One per line</small></span><textarea
                bind:value={excluded}
                onchange={savePreferences}
                rows="5"
                placeholder="C:\\folder"></textarea></label
            >
            {#if recentPaths.length}<div class="settings-action">
                <button
                  onclick={() => {
                    recentPaths = [];
                    savePreferences();
                  }}>Clear recent paths</button
                >
              </div>{/if}
          </section>
          <section aria-labelledby="index-heading">
            <h2 id="index-heading">Index</h2>
            <div class="settings-action">
              <button onclick={clearAnalysis} disabled={busy || !isTauri() || !scanPath}
                >Clear current analysis</button
              >
            </div>
          </section>
          {#if storageMode !== null}<ScanSchedules available={storageMode !== 'ephemeral'} onreview={(plan) => {
            if (!cleanupPreview && restoreReceipt === null && !showIssues && !helpOpen && !paletteOpen)
              cleanupPreview = plan;
            else void invoke('discard_cleanup', { id: plan.id }).catch(report);
          }} />{/if}
          <div class="settings-action">
            <button disabled={analysisBusy} onclick={() => void reviewAgentPlans()}
              >Review agent plans in Cleanup</button
            >
          </div>
          {#if storageMode === 'ephemeral'}
            <p>Agent connections require durable storage.</p>
          {:else}
            <AgentConnections />
          {/if}
        </section>
      {:else if view === 'cleanup'}
        <section class="cleanup-workbench" aria-label="Cleanup and operations">
          <div class="section-navigation" role="group" aria-label="Cleanup sections">
            {#each cleanupSections as section}<button
                aria-pressed={cleanupSection === section.id}
                disabled={analysisBusy}
                onclick={() => {
                  cleanupSection = section.id;
                  requestedPlanId = null;
                }}>{section.label}</button
              >{/each}
          </div>
          <div class="cleanup-content">
            {#if cleanupSection === 'requests'}
              <AgentPlanReview requestedId={requestedPlanId} />
            {:else if cleanupSection === 'transfers'}
              {#await import('./components/TransferCatalogue.svelte')}
                <p role="status">Opening transfers…</p>
              {:then { default: TransferCatalogue }}
                <TransferCatalogue onreview={(id) => void reviewAgentPlans(id)} />
              {:catch}
                <p role="alert">Could not open transfers. Reopen Voldiq to try again.</p>
              {/await}
            {:else if cleanupSection === 'activity'}
              <CleanupActivity
                {revision}
                {busy}
                onrestore={(receipt) => {
                  if (!busy && !cleanupPreview && restoreReceipt === null) restoreReceipt = receipt;
                }}
              />
            {:else if cleanupSection === 'empty-folders'}
              <EmptyFolders
                {indexId}
                {revision}
                enabled={ready && !busy && !historical && operation?.phase !== 'scanning'}
                onopen={(id) => {
                  view = 'explorer';
                  void open(id);
                }}
              />
            {:else if cleanupSection === 'custom-rules'}
              <CustomCleanupRules
                {indexId}
                {revision}
                enabled={ready && !busy && !historical && operation?.phase !== 'scanning'}
                durable={storageMode !== 'ephemeral'}
                scope={directory?.entry.id === scope ? { id: scope, path: directory.path } : null}
                weights={reviewWeights}
                onadd={addTrayFiles}
                onchanged={(ruleId) => {
                  trayGroups = trayGroups.filter(
                    ({ source }) => source.kind !== 'custom' || source.reference.id !== ruleId,
                  );
                }}
              />
            {:else if cleanupSection === 'windows'}
              <RecycleBin drive={volumePath} />
              <div class="cleanup-actions">
                <button
                  class="quiet-action"
                  disabled={busy}
                  onclick={async () => {
                    try {
                      await invoke('open_windows_storage');
                    } catch (problem) {
                      report(problem);
                    }
                  }}>Windows storage</button
                >
              </div>
            {:else}
              <CleanupRules
                initialRule={dashboardCleanupIndex !== null && dashboardCleanupIndex === indexId
                  ? 'old_files'
                  : undefined}
                weights={reviewWeights}
                onweights={(next) => {
                  reviewWeights = next;
                  savePreferences();
                }}
                application={applicationCleanup?.indexId === indexId
                  ? applicationCleanup.context
                  : null}
                onclearapplication={() => {
                  applicationCleanup = null;
                }}
                scanning={operation?.phase === 'scanning'}
                {revision}
                {busy}
                manageable={ready && !historical}
                onscan={start}
                onadd={addTrayFiles}
                onerror={report}
              />
            {/if}
          </div>
        </section>
      {:else if view === 'developer'}
        {#await import('./components/DeveloperStorage.svelte')}
          <p role="status">Opening developer storage…</p>
        {:then { default: DeveloperStorage }}
          {#key indexId}<DeveloperStorage
              enabled={ready && !busy}
              {revision}
              onopen={(id) => {
                view = 'explorer';
                void open(id);
              }}
              onerror={report}
            />
          {/key}
        {:catch}
          <p role="alert">Could not open developer storage. Reopen Voldiq to try again.</p>
        {/await}
      {:else if view === 'history'}
        {#await import('./components/History.svelte')}
          <p role="status">Opening history…</p>
        {:then { default: History }}
          <History
            {startingTrend}
            blocked={busy}
            enabled={ready && !busy && historical === null}
            onbusy={(value) => {
              analysisBusy = value;
            }}
            onload={loadSnapshot}
            onerror={report}
          />
        {:catch}
          <p role="alert">Could not open history. Reopen Voldiq to try again.</p>
        {/await}
      {:else}
        {#key indexId}
          {#if !ready && view !== 'duplicates'}<ScanWelcome
              {volume}
              {busy}
              native={isTauri()}
              scanning={operation?.phase === 'scanning'}
              recent={recentPaths}
              showGuide={!guideDismissed}
              onscan={(path) => {
                void start(path);
              }}
              onchoose={() => {
                void choose();
              }}
              onhelp={openHelp}
              onskip={() => {
                guideDismissed = true;
                savePreferences();
              }}
            >
              {#snippet scanOptions()}
                {#if view === 'overview' && operation?.phase !== 'scanning'}
                  <ScanProfileSelect bind:profile={scanProfile} disabled={busy} compact onchange={savePreferences} />
                {/if}
              {/snippet}
            </ScanWelcome>
          {:else}
            {#if indexedView && (explored.size || details)}
              <div class="exploration-bar" role="group" aria-label="Inspection selection">
                <span role="status" class:sr-only={!explored.size}>
                  {explored.size} selected for inspection
                </span>
                {#if explored.size || details}
                  <button
                    class="quiet-action"
                    onclick={() => {
                      clearExploration();
                      fileWorkspace?.focus();
                    }}>Clear inspection</button
                  >
                {/if}
                <details class="inspection-help">
                  <summary>Selection shortcuts</summary>
                  <p>
                    Ctrl+click toggles an item. Shift+click adds it. Ctrl+Space toggles a focused
                    item.
                  </p>
                </details>
                {#if indexId !== null && explored.size && ready && storageMode !== null && storageMode !== 'ephemeral' && isTauri()}
                  {#key indexId}
                    <TransferSelection {indexId} nodes={explored} disabled={busy} onreview={(id) => void reviewAgentPlans(id)} />
                  {/key}
                {/if}
              </div>
            {/if}
            <div
              bind:this={fileWorkspace}
              tabindex="-1"
              class:file-workspace={view === 'explorer' || view === 'large'}
              class:map-workspace={view === 'explorer' && explorerMap}
              class:has-details={details !== null}
            >
              {#if view === 'overview'}
                <Overview
                  onchoose={() => void choose()}
                  canChooseFolder={isTauri() && !busy}
                  ontrend={(capture, owner) => {
                    if (owner !== indexId || !ready || busy || scope !== 0 || view !== 'overview')
                      return;
                    navigate('history');
                    startingTrend = capture;
                  }}
                  manageable={ready && !historical}
                  reviewCleanupAvailable={ready && !historical && storageMode !== null && storageMode !== 'ephemeral' && isTauri()}
                  onreviewcleanup={(owner) => void reviewDashboardCleanup(owner)}
                  onreviewcache={(context) => {
                    if (indexId === null || busy || historical || context.scope !== scope) return;
                    applicationCleanup = { indexId, context };
                    dashboardCleanupIndex = null;
                    cleanupSection = 'candidates';
                    view = 'cleanup';
                    void tick().then(() =>
                      document.querySelector<HTMLElement>('.cleanup-rules')?.focus(),
                    );
                  }}
                  appFilters={query}
                  onapplication={(id) => {
                    void exploreApplication(id);
                  }}
                  scopeId={scope}
                  onexport={isTauri() ? exportMap : undefined}
                  exportDisabled={busy || !ready || indexId === null}
                  {indexId}
                  paused={busy}
                  {volume}
                  {directory}
                  {indexSource}
                  savedAt={historical && historical.id === indexSource?.snapshot_id
                    ? historical.captured
                    : null}
                  scanMethod={operation &&
                  operation.index_id === indexId &&
                  !operation.previous &&
                  operation.phase !== 'failed'
                    ? operation.method
                    : ''}
                  provisional={operation?.phase === 'scanning' &&
                    !operation.previous &&
                    operation.index_id === indexId}
                  {nodes}
                  {mapMode}
                  bind:depth={mapDepth}
                  bind:colorMode={mapColorMode}
                  mapIdentity={`${indexId}:${scope}:${cloudFilter ?? 'all'}`}
                  {cloudFilter}
                  queryState={mapQueryState}
                  oncloudfilter={changeCloudFilter}
                  onretry={() => {
                    void refresh(scope);
                  }}
                  {searchState}
                  searchIdentity={mapSearchKey}
                  {searchTotal}
                  onmode={(mode) => {
                    mapMode = mode;
                  }}
                  onback={() => {
                    if (details) details = null;
                    else if (directory?.entry.parent != null) void open(directory.entry.parent);
                  }}
                  {types}
                  selected={details}
                  {explored}
                  onclearExplore={clearExploration}
                  onselectMany={selectMany}
                  oncommand={mapCommand}
                  {sizeMode}
                  {reduceMotion}
                  animateNavigation={mapNavigation}
                  onmetric={(metric) => {
                    sizeMode = metric;
                    savePreferences();
                  }}
                  onselect={(id, operation) => {
                    void select(id, operation);
                  }}
                  onopen={(id, pointer = false) => {
                    void open(id, pointer);
                  }}
                  onopenranked={(id, pointer) => {
                    void open(id, pointer, 'explorer');
                  }}
                  onranklist={async (kind) => {
                    if (analysisBusy) return;
                    largeKind = kind;
                    minSizeBytes = 0;
                    sort = 'size';
                    navigate('large');
                    const owner = interactionToken;
                    await tick();
                    if (owner === interactionToken && view === 'large') fileWorkspace?.focus();
                  }}
                  onlist={() => {
                    void showFileList();
                  }}
                  ongrid={() => {
                    explorerMap = false;
                    fileRepresentation = 'grid';
                    view = 'explorer';
                  }}
                  ontype={(item) => {
                    withoutExtension = item.extension === null;
                    extension = item.extension ?? '';
                    view = 'explorer';
                  }}
                />
              {:else if view === 'duplicates'}
                <Duplicates
                  {indexId}
                  {scope}
                  live={historical === null}
                  enabled={ready && !busy}
                  onbusy={(value) => {
                    analysisBusy = value;
                  }}
                  onselect={(id) => {
                    void select(id);
                  }}
                  onissues={(items) => {
                    issues = items;
                    showIssues = true;
                  }}
                  onerror={report}
                  onadd={addTrayFiles}
                />
              {:else}<section class="panel explorer-panel">
                  {#if view === 'explorer' && !explorerMap}<div
                      class="workspace-view-switch section-navigation"
                      role="group"
                      aria-label="Storage representation"
                    >
                      <button
                        onclick={showExplorerMap}>Map</button
                      >
                      <button
                        aria-pressed={fileRepresentation === 'table'}
                        onclick={() => (fileRepresentation = 'table')}>List</button
                      >
                      <button
                        aria-pressed={fileRepresentation === 'grid'}
                        onclick={() => (fileRepresentation = 'grid')}>Grid</button
                      >
                    </div>{/if}
                  {#if view === 'explorer' && explorerMap}
                    <StorageMap
                      onexport={isTauri() ? exportMap : undefined}
                      exportDisabled={busy || !ready || indexId === null}
                      {nodes}
                      identity={`${indexId}:${scope}:${cloudFilter ?? 'all'}`}
                      {cloudFilter}
                      queryState={mapQueryState}
                      oncloudfilter={changeCloudFilter}
                      onretry={() => {
                        void refresh(scope);
                      }}
                      mode={mapMode}
                      bind:depth={mapDepth}
                      bind:colorMode={mapColorMode}
                      selected={details?.entry.id ?? null}
                      {explored}
                      scopeAncestors={directory
                        ? [directory.entry.id, ...directory.ancestors.map((entry) => entry.id)]
                        : []}
                      onclearExplore={clearExploration}
                      onselectMany={selectMany}
                      oncommand={mapCommand}
                      {searchState}
                      searchIdentity={mapSearchKey}
                      {searchTotal}
                      {sizeMode}
                      onmetric={(metric) => {
                        sizeMode = metric;
                        savePreferences();
                      }}
                      onmode={(mode) => {
                        mapMode = mode;
                      }}
                      onselect={(id, operation) => {
                        void select(id, operation);
                      }}
                      onopen={(id) => {
                        void open(id, true);
                      }}
                      onlist={() => {
                        void showFileList();
                      }}
                      ongrid={() => {
                        void showFileList('grid');
                      }}
                      onback={() => {
                        if (details) details = null;
                        else if (directory?.entry.parent != null) void open(directory.entry.parent);
                      }}
                      expanded={chartFocused}
                      onexpand={() => {
                        chartExpanded = !chartExpanded;
                      }}
                      itemsOpen={showMapList}
                      onitems={() => {
                        showMapList = !showMapList;
                      }}
                      oninspect={() => {
                        if (details) details = null;
                        else if (nodes.find((n) => n.id >= 0))
                          void select(nodes.find((n) => n.id >= 0)?.id ?? 0);
                      }}
                    />
                  {/if}
                  <div
                    class:map-list-hidden={view === 'explorer' && explorerMap && !showMapList}
                    class:map-list-visible={view === 'explorer' && explorerMap && showMapList}
                  >
                    <details class="file-filters">
                      <summary>Filters</summary>
                      <div class="filter-bar">
                        <CloudFilterSelect value={cloudFilter} onchange={changeCloudFilter} />
                        {#if view === 'explorer'}<label
                            >Size<select bind:value={sizeMode} onchange={savePreferences}>
                              <option value="logical">Logical bytes</option><option
                                value="allocated">Unique allocation</option
                              >
                            </select></label
                          >{/if}
                        <label
                          >Extension<input
                            bind:value={extension}
                            placeholder="All extensions"
                            disabled={withoutExtension}
                          /></label
                        >
                        <label class="extensionless-filter"
                          ><input type="checkbox" bind:checked={withoutExtension} />No extension</label
                        >{#if view === 'large'}<label
                            >Items<select bind:value={largeKind}
                              ><option value="file">Files</option><option value="directory"
                                >Folders</option
                              ></select
                            ></label
                          ><MinimumSizeField
                            bytes={minSizeBytes}
                            onchange={(bytes) => (minSizeBytes = bytes)}
                          />
                          <label>Modified before<input type="date" bind:value={before} /></label
                          >{/if}<label
                          >Sort<select bind:value={sort}
                            ><option value="size">Largest first</option><option value="name"
                              >Name</option
                            ><option value="modified">Newest first</option></select
                          ></label
                        ><button
                          class="quiet-action"
                          onclick={() => {
                            text = '';
                            extension = '';
                            withoutExtension = false;
                            before = '';
                            minSizeBytes = 100 * 1_048_576;
                            largeKind = 'file';
                            searchExpression = '';
                            changeCloudFilter(null);
                          }}>Reset filters</button
                        >
                      </div>
                    </details>
                    <FileTable
                      representation={view === 'explorer' && !explorerMap
                        ? fileRepresentation
                        : 'table'}
                      allocated={view === 'explorer' && sizeMode === 'allocated'}
                      paint={entryPaint}
                      onsort={(next) => {
                        sort = next;
                      }}
                      ranked={view === 'large'}
                      {query}
                      {revision}
                      selected={details?.entry.id ?? null}
                      {explored}
                      onclearExplore={clearExploration}
                      checked={selection}
                      manageable={!busy && historical === null}
                      oncheck={checkFile}
                      onselect={(entry, operation) => {
                        void select(entry.id, operation);
                      }}
                      onopen={(entry) => {
                        void open(entry.id);
                      }}
                      onerror={report}
                    />
                  </div>
                </section>{/if}
              {#if details}
                {@const observation = details.analysis.observation}
                {@const folder = directory?.entry}
                {@const share =
                  folder && folder.logical > 0 &&
                  (folder.id === details.entry.id ||
                    details.ancestors.some((ancestor) => ancestor.id === folder.id))
                    ? (details.entry.logical / folder.logical) * 100
                    : null}
                {@const dateMetric =
                  cloudFilter === null && mapCloud === null
                    ? mapMetrics.find((metric) => metric.id === details?.entry.id)
                    : undefined}
                <section class="details-panel" tabindex="-1" bind:this={detailsPanel}>
                  <div>
                    <Icon name={details.entry.kind === 'directory' ? 'folder' : 'file'} />
                    <h2>{details.entry.name}</h2>
                    <button
                      class="dismiss"
                      aria-label="Close details"
                      title="Close details"
                      onclick={() => {
                        invalidateInteraction();
                        details = null;
                      }}><Icon name="close" /></button
                    >
                  </div>
                  <p class="path">{details.path}</p>
                  <p class="detail-observation">
                    <strong>{details.analysis.kind === 'snapshot' ? 'Saved analysis' : 'Current analysis'}</strong>
                    <span>{observation ? date(observation.completed_at) : 'Analysis time unavailable'}</span>
                    {#if details.entry.incomplete || observation?.complete === false}
                      <span>Partial scan coverage</span>
                    {/if}
                  </p>
                  {#if details.sensitive}
                    <div class="sensitive-notice" role="note">
                      <strong><Icon name="warning" />Potentially sensitive</strong>
                      <p>{details.sensitive.reason}</p>
                      <p>
                        Name/location only; contents were not inspected for this warning. Excluded
                        from cleanup.
                      </p>
                    </div>
                  {/if}
                  <dl>
                    <div>
                      <dt>Logical size</dt>
                      <dd>{bytes(details.entry.logical)}</dd>
                    </div>
                    <div>
                      <dt>Unique allocated size</dt>
                      <dd>
                        {fileSizeLabel(details.entry, true)}
                      </dd>
                    </div>
                    <div>
                      <dt>Modified</dt>
                      <dd>{date(details.entry.modified)}</dd>
                    </div>
                    <div>
                      <dt>Type</dt>
                      <dd>
                        {entryKindLabel(details.entry)}
                      </dd>
                    </div>
                    <div>
                      <dt>Cloud state</dt>
                      <dd
                        title="Observed metadata only. No recall flag does not prove complete local content."
                      >
                        {cloudLabel(details.entry.cloud)}
                      </dd>
                    </div>
                    <div>
                      <dt>Map category</dt>
                      <dd>
                        <span
                          class="item-swatch"
                          style:background={categoryPaint({
                            id: details.entry.id,
                            name: details.entry.name,
                            value: details.entry.logical,
                            directory: details.entry.kind === 'directory',
                          }).fill}
                        ></span>{categoryLabel({
                          id: details.entry.id,
                          name: details.entry.name,
                          value: details.entry.logical,
                          directory: details.entry.kind === 'directory',
                        })}
                      </dd>
                    </div>
                    <div>
                      <dt>Share of indexed folder</dt>
                      <dd>
                        {share === null ? 'Unavailable' : `${share.toFixed(1)}% logical`}
                      </dd>
                    </div>
                    {#if details.entry.kind === 'directory'}<div>
                        <dt>Descendant modification</dt>
                        <dd>
                          {#if dateMetric}
                            {#if dateMetric.modified_total === 0}
                              No indexed files
                            {:else if dateMetric.latest_modified === null}
                              No dates recorded
                            {:else}
                              {date(dateMetric.latest_modified)}
                              · {dateMetric.modified_known} / {dateMetric.modified_total} dates known
                            {/if}
                          {:else}
                            {cloudFilter === null ? 'Unavailable' : 'Unavailable with cloud filter'}
                          {/if}
                        </dd>
                      </div>{/if}
                    {#if details.entry.kind === 'directory'}<div>
                        <dt>Files</dt>
                        <dd>{details.entry.files.toLocaleString()}</dd>
                      </div>{/if}
                  </dl>
                  <div class="detail-actions">
                    <button
                      disabled={busy ||
                        historical !== null ||
                        details.entry.kind !== 'file' ||
                        details.entry.incomplete ||
                        Boolean(details.sensitive)}
                      title={details.sensitive
                        ? 'Potentially sensitive items are excluded from cleanup'
                        : details.entry.kind === 'directory'
                          ? 'Select concrete files in the list before reviewing cleanup'
                          : 'Add this file to cleanup review'}
                      onclick={() => {
                        if (details?.entry.kind === 'file' && !details.sensitive) {
                          addTrayFiles({ kind: 'manual' }, [details.entry.id], indexId);
                        }
                      }}><Icon name="trash" />Add to review tray</button
                    >
                    <button
                      onclick={() => {
                        if (details) void reveal(details.entry.id);
                      }}><Icon name="external" />Show in Explorer</button
                    ><button
                      onclick={() => {
                        if (details) void copy(details.entry.id);
                      }}
                      disabled={!details.path_exact}
                      title={details.path_exact
                        ? 'Copy path'
                        : 'Path contains non-Unicode characters'}
                      ><Icon name="copy" />Copy path</button
                    >{#if details.entry.kind === 'directory'}<button
                        onclick={() => {
                          void open(details?.entry.id ?? 0);
                        }}
                        disabled={analysisBusy}><Icon name="folder" />Explore folder</button
                      >{/if}
                  </div>
                  {#if details.entry.kind === 'directory' && details.path_exact}
                    {#key details.path}<FolderNotes path={details.path} />{/key}
                  {/if}
                  {#if indexId !== null && historical === null && details.entry.kind === 'file' && !details.entry.incomplete && !details.sensitive}
                    {#key `${indexId}/${details.entry.id}`}
                      <FileInspection
                        {indexId}
                        id={details.entry.id}
                        paused={busy}
                        videoEligible={isTauri() &&
                          details.entry.cloud === 'not_placeholder' &&
                          details.entry.logical >= 1024 ** 2 &&
                          details.entry.logical <= 4 * 1024 ** 3 &&
                          /\.(mp4|mov)$/i.test(details.entry.name)}
                      />
                    {/key}
                  {/if}
                  {#if details.children}<div class="detail-children">
                      <h3>Children ({details.children.total.toLocaleString()})</h3>
                      <FolderComposition
                        children={details.children.items}
                        logical={details.entry.logical}
                      />
                      {#each details.children.items as child, position (child.id)}
                        <button
                          disabled={analysisBusy}
                          onclick={(event) => {
                            void activateChild(child, event.currentTarget);
                          }}
                        >
                          <span
                            class="child-icon"
                            style:color={entryPaint(child).fill}
                            aria-hidden="true"
                            ><Icon name={child.kind === 'directory' ? 'folder' : 'file'} /></span
                          >
                          <span title={child.name}>{child.name}</span><small
                            >{bytes(child.logical)}{#if child.incomplete}
                              · Partial{/if}</small
                          >
                        </button>
                      {/each}
                    </div>{/if}
                </section>{/if}
            </div>
          {/if}
        {/key}
      {/if}
    </main>
    {#if trayOpen}<CleanupTray
        {indexId}
        groups={trayGroups}
        target={trayTarget}
        {busy}
        preparing={trayPreparing}
        preparationProblem={trayProblem}
        canCancel={trayPrepareId !== null}
        onclose={closeTray}
        onremove={removeTrayFile}
        onclear={() => {
          if (!busy) trayGroups = [];
        }}
        ontarget={(value) => {
          trayTarget = value;
        }}
        onprepare={() => void prepareTray()}
        oncancel={() => void cancelTrayPreparation()}
      />{/if}
    <footer class="app-footer">
      <span>{isTauri() ? 'Voldiq 0.2.0' : 'Browser preview'}
        {#if storageMode === 'ephemeral'} · Temporary session · Changes last until you exit
        {:else if storageMode === 'portable'} · Portable{/if}
      </span><span
        >{ready && entryCount !== null ? `${entryCount.toLocaleString()} entries` : ''}</span
      >
    </footer>
  </div>
</div>

{#if paletteOpen}<CommandPalette
    {commands}
    {catalog}
    oncommand={runCommand}
    onclose={() => closePalette()}
    onreload={() => void loadWorkspaces()}
  />{/if}
{#if helpOpen}<WorkspaceHelp
    {view}
    chart={ready && view === 'explorer' && explorerMap}
    waitingForScan={!ready && (view === 'overview' || view === 'explorer' || view === 'large')}
    onclose={() => void closeHelp()}
  />{/if}
{#if showIssues}<div class="dialog-backdrop" role="presentation">
    <div
      role="dialog"
      tabindex="-1"
      aria-modal="true"
      aria-labelledby="issues-title"
      class="issues-dialog"
    >
      <div class="panel-heading">
        <h2 id="issues-title">Scan issues</h2>
        <button
          aria-label="Close scan issues"
          onclick={() => {
            showIssues = false;
          }}><Icon name="close" /></button
        >
      </div>
      {#if issues.length === 1000}<p>First 1,000 issues</p>{/if}
      <div class="issues-list">
        {#each issues as issue}<article>
            <strong>{issue.path}</strong>
            <p>{issue.message}</p>
          </article>{/each}
      </div>
    </div>
  </div>{/if}

{#if cleanupPreview}{#key cleanupPreview.id}<CleanupPreviewDialog
      plan={cleanupPreview}
      onclose={() => {
        cleanupPreview = null;
        if (cleanupNeedsRefresh) {
          cleanupNeedsRefresh = false;
          void start(scanPath);
        }
      }}
      onbusy={(value) => {
        analysisBusy = value;
      }}
      onchanged={() => {
        scanRequest += 1;
        adoptIndex(null);
        cleanupNeedsRefresh = true;
        invalidateRefresh();
        invalidateInteraction();
        ready = false;
        operation = null;
        details = null;
        directory = null;
        children = { items: [], total: 0 };
        types = emptyFileTypes;
      }}
      onerror={report}
    />{/key}{/if}

{#if restoreReceipt !== null}
  <RestorationDialog
    receipt={restoreReceipt}
    onbusy={(value) => {
      analysisBusy = value;
    }}
    onchanged={() => {
      scanRequest += 1;
      adoptIndex(null);
      restoreNeedsRefresh = true;
      invalidateRefresh();
      invalidateInteraction();
      ready = false;
      operation = null;
      details = null;
      directory = null;
      children = { items: [], total: 0 };
      types = emptyFileTypes;
      revision += 1;
    }}
    onclose={() => {
      restoreReceipt = null;
      if (restoreNeedsRefresh) {
        restoreNeedsRefresh = false;
        historical = null;
        if (scanPath) void start(scanPath);
      }
    }}
    onerror={report}
  />
{/if}
