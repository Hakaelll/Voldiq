<script lang="ts">
  import { invokeIndexed } from '../lib/index-context';
  import { onDestroy, untrack, tick } from 'svelte';
  import { bytes, type DeveloperPage, type DeveloperItem } from '../lib/types';
  import Icon from './Icon.svelte';
  import DockerStorage from './DockerStorage.svelte';
  import GitStorage from './GitStorage.svelte';
  let {
    enabled,
    revision,
    onopen,
    onerror,
  }: {
    enabled: boolean;
    revision: number;
    onopen: (id: number) => void;
    onerror: (problem: unknown) => void;
  } = $props();
  const labels = { dependencies: 'Dependencies', build: 'Build artifacts', cache: 'Cache' };
  const packageLabels = {
    project_associated: 'Project-associated',
    shared_store: 'Shared store',
    possible_remnant: 'Possible remnant',
    protected: 'Protected',
    unknown: 'Context unknown',
  };
  let section = $state<'projects' | 'git'>('projects');
  const limit = 50;
  let page = $state<DeveloperPage | null>(null);
  let selected = $state<DeveloperItem | null>(null);
  const colors = { dependencies: '#075bdd', build: '#087f8c', cache: '#ed701b' };
  let loadState = $state<'loading' | 'ready' | 'unavailable'>('loading');
  let offset = $state(0);
  let category = $state<DeveloperItem['category'] | ''>('');
  let sort = $state<'size' | 'name'>('size');
  let totalLogical = $derived(
    page?.categories?.reduce((sum, group) => sum + group.logical, 0) ?? 0,
  );
  let totalDirectories = $derived(
    page?.categories?.reduce((sum, group) => sum + group.directories, 0) ?? 0,
  );
  let generation = 0;
  let region: HTMLDivElement;
  let detailsRegion: HTMLElement;
  async function load(next: number): Promise<void> {
    const token = ++generation;
    const focusTarget = document.activeElement;
    const restoreFocus =
      region?.contains(document.activeElement) && !detailsRegion?.contains(document.activeElement);
    loadState = 'loading';
    selected = null;
    try {
      const result = await invokeIndexed<DeveloperPage>('query_developer_storage', {
        query: { scope: 0, offset: next, limit, category: category || null, sort },
      });
      if (token !== generation) return;
      page = result;
      selected = result.items[0] ?? null;
      offset = next;
      loadState = 'ready';
    } catch (problem) {
      if (token !== generation) return;
      loadState = 'unavailable';
      onerror(problem);
    }
    if (restoreFocus) {
      await tick();
      if (token === generation) {
        if (focusTarget instanceof HTMLElement && focusTarget.isConnected) {
          if (document.activeElement === document.body) focusTarget.focus();
        } else region?.focus();
      }
    }
  }
  $effect(() => {
    revision;
    category;
    sort;
    if (enabled && section === 'projects')
      untrack(() => {
        offset = 0;
        void load(0);
      });
    else {
      generation += 1;
      page = null;
      selected = null;
    }
  });
  onDestroy(() => {
    generation += 1;
  });
</script>

<nav class="section-navigation developer-navigation" aria-label="Developer storage views">
  <button aria-pressed={section === 'projects'} onclick={() => (section = 'projects')}
    >Projects</button
  >
  <button aria-pressed={section === 'git'} onclick={() => (section = 'git')}
    >Git repositories</button
  >
</nav>

{#if section === 'git'}
  <GitStorage {enabled} {revision} {onopen} />
{/if}
<div
  class="developer-storage"
  hidden={section !== 'projects'}
  bind:this={region}
  role="region"
  aria-label="Developer storage"
  tabindex="-1"
  aria-busy={enabled && loadState === 'loading'}
>
  {#if enabled && page}
    <div class="developer-summary">
      <span>{totalDirectories.toLocaleString()} directories · {bytes(totalLogical)} logical</span
      ><button disabled={loadState === 'loading'} onclick={() => load(0)}
        ><Icon name="scan" />Refresh</button
      >
    </div>
    {#if page.categories}<div class="developer-distribution">
        <div class="developer-bar" aria-hidden="true">
          {#each page.categories.filter((group) => group.logical > 0) as group}<span
              style:flex-grow={group.logical}
              style:background={colors[group.category]}
              title={`${labels[group.category]}: ${bytes(group.logical)}`}
            ></span>{/each}
        </div>
        <div
          class="developer-legend"
          role="group"
          aria-label="Filter developer storage by category"
        >
          {#each page.categories as group}<button
              class:active={category === group.category}
              aria-pressed={category === group.category}
              disabled={loadState === 'loading'}
              onclick={() => {
                category = category === group.category ? '' : group.category;
              }}
            >
              <span class="category-swatch" style:background={colors[group.category]}></span>
              <div>
                <strong>{labels[group.category]}</strong>
                <span class="category-value"
                  >{bytes(group.logical)}
                  <span
                    >({totalLogical
                      ? ((group.logical / totalLogical) * 100).toFixed(1)
                      : '0.0'}%)</span
                  ></span
                >
                <small>{group.directories.toLocaleString()} directories</small>
              </div>
            </button>{/each}
        </div>
      </div>{/if}
  {/if}
  <div class="developer-layout">
    <div class="developer-list">
      <div class="developer-list-heading">
        <h2>Projects and caches</h2>
        <div class="developer-filters">
          <button
            class:active={category === ''}
            aria-pressed={category === ''}
            disabled={!enabled || loadState === 'loading'}
            onclick={() => {
              category = '';
            }}>All categories</button
          >
          <div class="section-navigation developer-order" role="group" aria-label="Sort directories">
            <button aria-pressed={sort === 'size'} disabled={!enabled} onclick={() => (sort = 'size')}
              >Largest first</button
            >
            <button aria-pressed={sort === 'name'} disabled={!enabled} onclick={() => (sort = 'name')}
              >Name</button
            >
          </div>
        </div>
      </div>
      {#if !enabled}
        <div class="developer-empty">Scan a drive or folder</div>
      {:else if loadState === 'loading'}
        <div class="developer-empty" role="status">Loading…</div>
      {:else if loadState === 'unavailable'}
        <div class="developer-empty"><button onclick={() => load(offset)}>Retry</button></div>
      {:else if page}
        {#if page.items.length === 0}<div class="developer-empty">
            {category ? 'No matching directories' : 'No indexed developer storage'}
          </div>
        {:else}
          <div class="developer-scroll">
            <table>
              <thead
                ><tr
                  ><th>Path</th><th>Category and tool</th><th class="number">Logical size</th><th
                    class="number">Allocated</th
                  ></tr
                ></thead
              >
              <tbody
                >{#each page.items as item (item.id)}<tr class:selected={selected?.id === item.id}>
                    <td class="developer-path"
                      ><button
                        title={item.path}
                        aria-label={`Details for ${item.path}`}
                        onclick={() => {
                          selected = item;
                        }}><Icon name="folder" /><span>{item.path}</span></button
                      >{#if item.incomplete}<span class="partial">Partial</span>{/if}</td
                    >
                    <td>
                      <span class="developer-item-category">
                        <span class="category-swatch" style:background={colors[item.category]}></span>
                        {item.package_context
                          ? packageLabels[item.package_context.status]
                          : labels[item.category]}
                      </span>
                      <span class="developer-item-tool">{item.tool}</span>
                    </td><td class="number">{bytes(item.logical)}</td><td class="number"
                      >{item.allocation_known ? bytes(item.allocated) : 'Unknown'}</td
                    >
                  </tr>{/each}</tbody
              >
            </table>
          </div>
          <div class="developer-pages">
            <span>{offset + 1}–{offset + page.items.length} of {page.total}</span><button
              disabled={offset === 0}
              onclick={() => load(Math.max(0, offset - limit))}>Previous</button
            ><button disabled={offset + limit >= page.total} onclick={() => load(offset + limit)}
              >Next</button
            >
          </div>
        {/if}
      {/if}
    </div>
    <aside
      class="developer-details"
      aria-label="Developer storage details"
      bind:this={detailsRegion}
    >
      {#if selected}
        <div class="developer-detail-heading">
          <Icon name="folder" size={28} />
          <h2>{selected.path.split(/[\\/]/).at(-1) || selected.path}</h2>
          {#if selected.incomplete}<span class="partial">Partial</span>{/if}
        </div>
        <p class="detail-path">{selected.path}</p>
        <dl>
          <div>
            <dt>Category</dt>
            <dd>
              <span class="category-swatch" style:background={colors[selected.category]}
              ></span>{labels[selected.category]}
            </dd>
          </div>
          <div>
            <dt>Tool</dt>
            <dd>{selected.tool}</dd>
          </div>
          <div>
            <dt>Logical size</dt>
            <dd>{bytes(selected.logical)}</dd>
          </div>
          <div>
            <dt>Allocated</dt>
            <dd>{selected.allocation_known ? bytes(selected.allocated) : 'Unknown'}</dd>
          </div>
          <div>
            <dt>Files</dt>
            <dd>{selected.files.toLocaleString()}</dd>
          </div>
        </dl>
        {#if selected.package_context}<section class="package-context" aria-label="Package context">
            <h3>{packageLabels[selected.package_context.status]}</h3>
            <p>{selected.package_context.evidence}</p>
            <p class="package-provenance">
              Evidence rules v{selected.package_context.rule_version}
              {#if selected.package_context.marker_modified !== null}
                <span aria-hidden="true"> · </span>
                <span>Marker modified {new Date(
                  selected.package_context.marker_modified * 1000,
                ).toLocaleDateString()}</span>
              {/if}
            </p>
            <p>
              Current use and actual recoverable space are unknown. Files may be shared or linked.
            </p>
          </section>{/if}
        <button
          class="primary open-developer"
          onclick={() => {
            if (selected) onopen(selected.id);
          }}
          disabled={!enabled}><Icon name="folder" />Open folder</button
        >
      {/if}
      <DockerStorage />
    </aside>
  </div>
</div>

<style>
  .package-provenance {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .developer-navigation {
    margin-bottom: 12px;
  }
  .developer-storage {
    min-width: 0;
  }
  .developer-summary,
  .developer-pages {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 0;
  }
  .developer-summary > span,
  .developer-pages > span {
    margin-right: auto;
    color: var(--muted);
    font-size: 12px;
  }
  .developer-summary {
    padding-top: 0;
  }
  .developer-pages {
    border-top: 1px solid var(--border);
  }
  .developer-scroll {
    overflow: auto;
    overscroll-behavior: contain;
  }
  table {
    width: 100%;
    min-width: 620px;
    table-layout: fixed;
    border-collapse: collapse;
    font-size: 13px;
  }
  th,
  td {
    text-align: left;
    padding: 10px 12px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }
  th {
    font-weight: 500;
    color: var(--muted);
  }
  th:nth-child(2) {
    width: 156px;
  }
  th:nth-child(n + 3) {
    width: 105px;
  }
  tr.selected {
    background: var(--selected);
  }
  tr.selected .developer-path button {
    font-weight: 600;
  }
  tbody tr:last-child td {
    border-bottom: 0;
  }
  td {
    padding-block: 7px;
  }
  .developer-item-category {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .developer-item-category .category-swatch {
    margin: 0;
  }
  .developer-item-tool {
    display: block;
    margin: 2px 0 0 22px;
    color: var(--muted);
    font-size: 11px;
  }
  .developer-path {
    min-width: 0;
  }
  .developer-path button {
    border: 0;
    background: transparent;
    padding: 0;
    width: 100%;
    min-width: 0;
    justify-content: flex-start;
  }
  .developer-path button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .developer-path button :global(svg) {
    flex-shrink: 0;
  }
  .developer-path .partial {
    display: block;
    margin-top: 3px;
    font-size: 12px;
  }
  .developer-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    border-top: 1px solid var(--border);
  }
  .developer-list {
    min-width: 0;
    padding: 22px 0;
  }
  .developer-list h2 {
    font-size: 21px;
    margin-bottom: 22px;
  }
  .developer-list-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    flex-wrap: wrap;
    margin-bottom: 20px;
  }
  .developer-list-heading h2 {
    margin: 0;
  }
  .developer-filters {
    display: flex;
    align-items: center;
    gap: 8px 16px;
    flex-wrap: wrap;
    min-width: 0;
  }
  .developer-order {
    margin: 0;
    border: 0;
    column-gap: 14px;
  }
  .developer-order button {
    min-height: 34px;
    padding-block: 6px;
    font-size: 13px;
  }
  .developer-details {
    min-width: 0;
    border-top: 1px solid var(--border);
    padding: 22px 0;
  }
  .developer-detail-heading {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .developer-detail-heading h2 {
    font-size: 23px;
    overflow-wrap: anywhere;
    min-width: 0;
    flex: 1;
  }
  .developer-detail-heading .partial {
    flex-shrink: 0;
    font-size: 12px;
  }
  .detail-path {
    font-size: 13px;
    overflow-wrap: anywhere;
    margin: 12px 0 20px;
  }
  dl {
    display: grid;
    gap: 15px;
    border-top: 1px solid var(--border);
    padding: 20px 0;
    margin: 0;
  }
  dl > div {
    display: grid;
    grid-template-columns: 100px minmax(0, 1fr);
    gap: 20px;
    font-size: 13px;
  }
  dt {
    color: var(--secondary);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .package-context {
    border-top: 1px solid var(--border);
    padding: 14px 0;
    font-size: 13px;
  }
  .package-context h3 {
    font-size: 14px;
    margin: 0 0 7px;
  }
  .package-context p {
    margin: 5px 0;
    color: var(--secondary);
  }
  .open-developer {
    width: 100%;
  }
  .developer-distribution {
    padding: 12px 0 24px;
  }
  .developer-bar {
    height: 44px;
    display: flex;
    gap: 1px;
    overflow: hidden;
    border-radius: var(--radius);
    background: var(--surface);
  }
  .developer-bar > span {
    flex-basis: 0;
    min-width: 0;
  }
  .developer-legend {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 20px;
    padding-top: 18px;
  }
  .developer-legend > button {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    min-width: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    text-align: left;
    justify-content: flex-start;
    padding: 12px;
    white-space: normal;
  }
  .developer-legend > button:hover {
    background: var(--surface);
  }
  .developer-legend > button.active,
  .developer-filters > button.active {
    background: var(--selected);
  }
  .developer-legend > button > div {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .category-value {
    display: block;
    margin-top: 6px;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }
  .category-value > span {
    font-size: 12px;
    color: var(--secondary);
  }
  .developer-legend strong {
    font-size: 14px;
  }
  .developer-legend small {
    display: block;
    margin-top: 6px;
    color: var(--secondary);
    font-size: 12px;
  }
  .category-swatch {
    display: inline-block;
    width: 14px;
    height: 14px;
    flex-shrink: 0;
    border-radius: 2px;
    margin-right: 8px;
    vertical-align: middle;
  }
  .developer-legend .category-swatch {
    margin: 2px 0 0;
  }
  @media (min-width: 1200px) {
    .developer-layout {
      grid-template-columns: minmax(0, 1fr) 340px;
    }
    .developer-list {
      padding-right: 20px;
    }
    .developer-details {
      border-top: 0;
      border-left: 1px solid var(--border);
      padding-left: 24px;
    }
  }
  @media (max-width: 840px) {
    .developer-legend {
      grid-template-columns: minmax(0, 1fr);
      gap: 2px;
      padding-top: 8px;
    }
    .developer-legend > button {
      padding: 8px;
    }
    .developer-legend > button > div {
      display: flex;
      align-items: baseline;
      flex-wrap: wrap;
      gap: 3px 10px;
    }
    .developer-legend .category-value,
    .developer-legend small {
      margin: 0;
    }
  }
  .number {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .partial {
    color: var(--muted);
  }
  .developer-empty {
    min-height: 180px;
    display: grid;
    place-items: center;
    color: var(--muted);
    font-size: 13px;
  }
</style>
