<script lang="ts">
  import type { MemoryFile, Session } from '@harbor/bindings';

  import { getMemory } from '../../lib/api/sessions';
  import { formatTokens, repoName } from '../../lib/utils/format';
  import { toBlocks } from '../../lib/utils/markdown';

  let { session }: { session: Session | null } = $props();

  let files = $state<MemoryFile[] | null>(null);
  let chosen = $state<string | null>(null);
  let error = $state('');

  $effect(() => {
    const wanted = session?.id ?? null;
    files = null;
    getMemory(session)
      .then((list) => {
        if (wanted !== (session?.id ?? null)) return;
        files = list;
        if (!list.some((f) => f.path === chosen)) chosen = list[0]?.path ?? null;
      })
      .catch((e) => (error = String(e)));
  });

  const current = $derived(files?.find((f) => f.path === chosen) ?? null);
  const groups = $derived(
    (
      [
        ['central', 'Central memory', 'User-level. Loaded in every project.'],
        ['local', 'Local memory', session ? `Project-level. Only in ${repoName(session.cwd)}.` : 'Open a session to see its project memory.'],
      ] as const
    ).map(([scope, title, note]) => {
      const items = (files ?? []).filter((f) => f.scope === scope);
      return { scope, title, note, items, tokens: items.reduce((n, f) => n + f.tokens, 0) };
    }),
  );
</script>

<div class="memory">
  <nav aria-label="Memory files">
    {#each groups as group (group.scope)}
      <h2>{group.title} <span class="count">{group.items.length ? `about ${formatTokens(group.tokens)} tokens` : ''}</span></h2>
      <p class="note">{group.note}</p>
      {#each group.items as file (file.path)}
        <button aria-current={file.path === chosen} title={file.path} onclick={() => (chosen = file.path)}>
          <span class="name">{file.name}</span><span class="count">{formatTokens(file.tokens)}</span>
        </button>
      {:else}
        {#if files && (group.scope === 'central' || session)}<p class="note">No files.</p>{/if}
      {/each}
    {/each}
  </nav>

  <article aria-busy={!files && !error}>
    {#if error}
      <p role="alert">{error}</p>
    {:else if !files}
      <p class="note">Reading memory files…</p>
    {:else if !current}
      <p class="note">No memory files found.</p>
    {:else}
      <header>
        <h1>{current.name}</h1>
        <p class="path">{current.path}</p>
        <p class="note">Read-only here. Edit the file in your editor; token count is an estimate.</p>
      </header>
      {#each toBlocks(current.content) as block, i (i)}
        {#if block.kind === 'heading'}
          <p class="h h{block.level}">{block.text}</p>
        {:else if block.kind === 'item'}
          <p class="item">{block.text}</p>
        {:else if block.kind === 'code'}
          <pre>{block.text}</pre>
        {:else}
          <p>{block.text}</p>
        {/if}
      {/each}
    {/if}
  </article>
</div>

<style>
  .memory {
    display: flex;
    height: 100%;
    min-height: 0;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 1px;
    width: 280px;
    flex: none;
    padding: 14px 8px;
    overflow-y: auto;
    border-right: 1px solid var(--border-subtle);
  }

  h2 {
    margin: 10px 8px 0;
    font-size: inherit;
    font-weight: 550;
  }

  h2:first-child {
    margin-top: 0;
  }

  .note {
    margin: 0 8px 6px;
    font-size: 12px;
    color: var(--text-3);
  }

  .count {
    padding-left: 4px;
    font-size: 11.5px;
    font-weight: 400;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }

  button {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  button:hover,
  button[aria-current='true'] {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  article {
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex: 1;
    min-width: 0;
    max-width: 820px;
    padding: 22px 26px 28px;
    overflow-y: auto;
    line-height: 1.6;
  }

  article p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  header {
    margin-bottom: 8px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--border-subtle);
  }

  header .note {
    margin: 6px 0 0;
  }

  h1 {
    margin: 0;
    font-size: 18px;
    font-weight: 550;
  }

  .path {
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-3);
  }

  .h {
    margin-top: 8px;
    font-weight: 550;
  }

  .h1 {
    font-size: 16px;
  }

  .h2 {
    font-size: 14px;
  }

  .item {
    padding-left: 16px;
    text-indent: -12px;
  }

  .item::before {
    content: '•';
    display: inline-block;
    width: 12px;
    text-indent: 0;
    color: var(--text-3);
  }

  pre {
    margin: 0;
    padding: 10px 12px;
    overflow-x: auto;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-inset);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
