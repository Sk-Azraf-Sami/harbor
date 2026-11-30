<script lang="ts">
  import type { Session, Turn } from '@harbor/bindings';

  import { tick } from 'svelte';

  import { getTranscript } from '../../lib/api/sessions';
  import Markdown from '../../lib/components/Markdown.svelte';

  let { session, focusPrompt = null }: { session: Session; focusPrompt?: number | null } = $props();

  let root: HTMLDivElement;

  let turns = $state<Turn[]>([]);
  let status = $state<'loading' | 'ready' | 'error'>('loading');

  let shownId = '';

  $effect(() => {
    const wanted = session.id;
    // Opening another session shows "loading"; the same session growing is swapped in quietly.
    const sameSession = wanted === shownId;
    if (!sameSession) status = 'loading';
    getTranscript(session)
      .then(async (list) => {
        // A slower earlier request must not overwrite the session now on screen.
        if (wanted !== session.id) return;
        const box = root.parentElement;
        const atBottom = !!box && box.scrollHeight - box.scrollTop - box.clientHeight < 40;
        turns = list;
        shownId = wanted;
        status = 'ready';
        // Someone reading the end follows new messages; someone who scrolled up is left where they are.
        if (sameSession && atBottom) {
          await tick();
          root.lastElementChild?.scrollIntoView({ block: 'end' });
        }
      })
      .catch(() => (status = 'error'));
  });

  const promptNumber = $derived.by(() => {
    let n = -1;
    return turns.map((turn) => (turn.role === 'user' ? ++n : -1));
  });

  // A session opens at its latest message, the way a chat does; picking a prompt jumps to that one.
  let placedFor = '';

  $effect(() => {
    if (status !== 'ready') return;
    const key = `${shownId}:${focusPrompt}`;
    if (key === placedFor) return;
    placedFor = key;
    const target = focusPrompt === null ? root.lastElementChild : root.querySelector(`[data-prompt="${focusPrompt}"]`);
    void tick().then(() => target?.scrollIntoView({ block: focusPrompt === null ? 'end' : 'center' }));
  });
</script>

<div class="transcript" aria-label="Transcript" aria-busy={status === 'loading'} bind:this={root}>
  {#if status === 'error'}
    <p role="alert">This session's file could not be read.</p>
  {:else if status === 'ready' && turns.length === 0}
    <p class="note">This session has no messages yet.</p>
  {:else}
    {#each turns as turn, i (i)}
      <article
        class={turn.role}
        class:focused={promptNumber[i] === focusPrompt && focusPrompt !== null}
        data-prompt={promptNumber[i] >= 0 ? promptNumber[i] : undefined}
      >
        <span class="mark" aria-hidden="true">{turn.role === 'user' ? '>' : '●'}</span>
        <div class="body">
          <span class="sr-only">{turn.role === 'user' ? 'You' : 'Claude'}:</span>
          <!-- Your own prompts stay exactly as typed; only Claude's replies are written in Markdown. -->
          {#if turn.text && turn.role === 'user'}<p>{turn.text}</p>{:else if turn.text}<Markdown text={turn.text} />{/if}
          {#each turn.tools as tool, t (t)}
            <p class="tool">⎿ {tool}</p>
          {/each}
        </div>
      </article>
    {/each}
  {/if}
</div>

<style>
  .transcript {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 16px 20px;
    font-family: var(--font-mono);
    line-height: 1.65;
  }

  article {
    display: flex;
    gap: 10px;
    padding: 2px 6px;
    margin: -2px -6px;
    border-radius: 5px;
  }

  .focused {
    background: var(--accent-subtle);
  }

  .mark {
    flex: none;
    width: 1.2em;
    color: var(--accent-text);
  }

  .body {
    min-width: 0;
  }

  p {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .user p {
    font-weight: 500;
  }

  .tool {
    color: var(--text-2);
  }

  .note {
    color: var(--text-3);
    font-family: var(--font-ui);
  }

  [role='alert'] {
    color: var(--danger-text);
    font-family: var(--font-ui);
  }
</style>
