<script lang="ts">
  import type { ImagePreview, Session } from '@harbor/bindings';

  import { getImagePreview } from '../../lib/api/sessions';
  import { layout } from '../../lib/stores/layout.svelte';

  interface Props {
    session: Session;
    file: string;
    onclose: () => void;
  }

  let { session, file, onclose }: Props = $props();

  let image = $state<ImagePreview | null>(null);
  let error = $state('');

  $effect(() => {
    const wanted = `${session.id}\n${file}`;
    image = null;
    error = '';
    getImagePreview(session, file)
      .then((result) => {
        if (wanted === `${session.id}\n${file}`) image = result;
      })
      .catch((e) => (error = String(e)));
  });

  const versions = $derived(
    image
      ? ([
          ['Before', image.before],
          ['After', image.after],
        ] as const).filter(([, data]) => data !== null)
      : [],
  );
  const dark = $derived(layout.imageBackdrop === 'dark');
</script>

<section aria-label="Preview of {file}">
  <header>
    <span class="path" title={file}>&lrm;{file}</span>
    <button class="text" onclick={() => (layout.imageBackdrop = dark ? 'light' : 'dark')}>
      {dark ? 'Dark backdrop' : 'Light backdrop'}
    </button>
    <button class="close" aria-label="Close file preview" title="Close file preview" onclick={onclose}>×</button>
  </header>

  <div class="scroll" aria-busy={!image && !error}>
    {#if error}
      <p role="alert">{error}</p>
    {:else if !image}
      <p class="note">Loading image…</p>
    {:else if versions.length === 0}
      <p class="note">This image is too large to preview, or it is no longer there.</p>
    {:else}
      <div class="grid" class:two={versions.length === 2}>
        {#each versions as [label, data] (label)}
          <figure>
            <figcaption>{versions.length === 2 ? label : image.before === null ? 'New file' : 'Deleted'}</figcaption>
            <div class="canvas" class:dark>
              <img src="data:{image.mime};base64,{data}" alt="{file}, {label.toLowerCase()}" />
            </div>
          </figure>
        {/each}
      </div>
    {/if}
  </div>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    height: 100%;
  }

  header {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
    height: 36px;
    padding: 0 6px 0 12px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
  }

  button {
    height: 24px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-3);
  }

  button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .text {
    padding: 0 7px;
    font-size: 12px;
  }

  .close {
    width: 24px;
    font-size: 15px;
    line-height: 1;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    padding: 14px;
    overflow: auto;
  }

  .grid {
    display: grid;
    gap: 12px;
  }

  .grid.two {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  figure {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
  }

  figcaption {
    font-size: 11.5px;
    color: var(--text-3);
  }

  /* The checker shows where an image is transparent; its colours are fixed so they do not follow the app theme. */
  .canvas {
    display: flex;
    justify-content: center;
    padding: 14px;
    border: 1px solid var(--border-subtle);
    border-radius: 8px;
    background: #fff repeating-conic-gradient(#ececef 0% 25%, transparent 0% 50%) 0 0 / 16px 16px;
  }

  .canvas.dark {
    background: #1b1b1f repeating-conic-gradient(#26262b 0% 25%, transparent 0% 50%) 0 0 / 16px 16px;
  }

  img {
    max-width: 100%;
    height: auto;
  }

  .note,
  [role='alert'] {
    margin: 0;
    color: var(--text-3);
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
