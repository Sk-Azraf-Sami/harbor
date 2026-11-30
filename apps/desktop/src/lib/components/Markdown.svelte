<script lang="ts">
  import { openUrl } from '../api/client';
  import { toBlocks, toSpans } from '../utils/markdown';

  let { text }: { text: string } = $props();

  const blocks = $derived(toBlocks(text));
</script>

<!-- Built from parsed pieces, never from raw HTML, so nothing in a transcript or a memory file can run. -->
{#snippet inline(source: string)}
  {#each toSpans(source) as span, i (i)}
    {#if span.kind === 'bold'}<strong>{span.text}</strong>{:else if span.kind === 'italic'}<em>{span.text}</em
      >{:else if span.kind === 'code'}<code>{span.text}</code>{:else if span.kind === 'link' && /^https?:\/\//.test(span.href ?? '')}<button
        class="link"
        title={span.href}
        onclick={() => void openUrl(span.href ?? '').catch(() => {})}>{span.text}</button
      >{:else if span.kind === 'link'}<span class="link" title={span.href}>{span.text}</span>{:else}{span.text}{/if}
  {/each}
{/snippet}

<div class="md">
  {#each blocks as block, i (i)}
    {#if block.kind === 'heading'}
      <p class="h h{block.level}">{@render inline(block.text)}</p>
    {:else if block.kind === 'item'}
      <p class="item"><span class="marker">{block.marker}</span><span>{@render inline(block.text)}</span></p>
    {:else if block.kind === 'code'}
      <pre>{block.text}</pre>
    {:else}
      <p>{@render inline(block.text)}</p>
    {/if}
  {/each}
</div>

<style>
  .md {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .h {
    margin-top: 6px;
    font-weight: 600;
  }

  .h1 {
    font-size: 1.2em;
  }

  .h2 {
    font-size: 1.08em;
  }

  .item {
    display: flex;
    gap: 8px;
  }

  .marker {
    flex: none;
    min-width: 1em;
    color: var(--text-3);
  }

  strong {
    font-weight: 650;
  }

  code {
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--surface-3);
    font-family: var(--font-mono);
    font-size: 0.94em;
  }

  button.link {
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    cursor: pointer;
  }

  .link {
    color: var(--accent-text);
    text-decoration: underline;
    text-decoration-color: var(--accent-border);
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
    line-height: 1.5;
  }
</style>
