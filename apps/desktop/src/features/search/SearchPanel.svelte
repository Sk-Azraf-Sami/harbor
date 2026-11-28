<script lang="ts">
  import type { SearchHit } from '@harbor/bindings';

  import { searchSessions } from '../../lib/api/sessions';

  let { onopen }: { onopen: (sessionId: string) => void } = $props();

  let query = $state('');
  let regex = $state(false);
  let hits = $state<SearchHit[]>([]);
  let status = $state<'idle' | 'searching' | 'done' | 'error'>('idle');
  let message = $state('');

  const DELAY_MS = 300;

  $effect(() => {
    const text = query.trim();
    const asRegex = regex;
    if (!text) {
      hits = [];
      status = 'idle';
      return;
    }
    // Wait for a pause in typing; each search reads every session file.
    const timer = setTimeout(() => {
      status = 'searching';
      searchSessions(text, asRegex)
        .then((found) => {
          if (text !== query.trim() || asRegex !== regex) return;
          hits = found;
          status = 'done';
        })
        .catch((e) => {
          message = String(e);
          status = 'error';
        });
    }, DELAY_MS);
    return () => clearTimeout(timer);
  });

  const total = $derived(hits.reduce((n, h) => n + h.total, 0));
</script>

<section aria-label="Search transcripts">
  <header>
    <h2>Search transcripts</h2>
    <label class="sr-only" for="transcript-search">Text to find</label>
    <input id="transcript-search" type="search" placeholder="Text to find in every session" bind:value={query} />
    <label class="option"><input type="checkbox" bind:checked={regex} /> Regular expression</label>
  </header>

  <div class="scroll" aria-live="polite" aria-busy={status === 'searching'}>
    {#if status === 'idle'}
      <p class="note">Looks inside your prompts, Claude's replies and tool calls.</p>
    {:else if status === 'error'}
      <p role="alert">{message}</p>
    {:else if status === 'searching' && hits.length === 0}
      <p class="note">Searching…</p>
    {:else if hits.length === 0}
      <p class="note">No matches. Try fewer words or check the spelling.</p>
    {:else}
      <p class="note">{total} {total === 1 ? 'match' : 'matches'} in {hits.length} {hits.length === 1 ? 'session' : 'sessions'}</p>
      {#each hits as hit (hit.sessionId)}
        <button class="hit" onclick={() => onopen(hit.sessionId)}>
          <span class="title">{hit.title ?? 'Untitled session'} <span class="count">{hit.total}</span></span>
          {#each hit.matches as match, i (i)}
            <span class="line">{match.before}<mark>{match.hit}</mark>{match.after}</span>
          {/each}
        </button>
      {/each}
    {/if}
  </div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
    height: 100%;
  }

  header {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 8px 6px;
  }

  h2 {
    margin: 0 4px;
    font-size: inherit;
    font-weight: 550;
  }

  input[type='search'] {
    height: 26px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--surface-1);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .option {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 4px;
    font-size: 12px;
    color: var(--text-2);
  }

  .option input {
    margin: 0;
    accent-color: var(--accent);
  }

  .scroll {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
    min-height: 0;
    padding: 0 6px 6px;
    overflow-y: auto;
  }

  .note,
  [role='alert'] {
    margin: 0;
    padding: 6px 10px;
    font-size: 12px;
    color: var(--text-3);
  }

  [role='alert'] {
    color: var(--danger-text);
    overflow-wrap: anywhere;
  }

  .hit {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: none;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
  }

  .hit:hover {
    background: var(--surface-2);
  }

  .title {
    font-weight: 500;
  }

  .count {
    padding-left: 4px;
    font-weight: 400;
    font-size: 11.5px;
    color: var(--text-3);
  }

  .line {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-2);
    overflow-wrap: anywhere;
  }

  mark {
    padding: 0 2px;
    border-radius: 3px;
    background: var(--warning-subtle);
    color: var(--warning-text);
  }
</style>
