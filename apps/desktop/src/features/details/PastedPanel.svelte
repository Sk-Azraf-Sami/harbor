<script lang="ts">
  import type { Attachment, PastedImage, Session } from '@harbor/bindings';

  import { getAttachments, getPastedImage } from '../../lib/api/sessions';

  interface Props {
    session: Session;
    /** The item asked for by clicking its placeholder in the terminal, to open straight away. */
    wanted: { kind: 'image' | 'text'; number: number } | null;
  }

  let { session, wanted }: Props = $props();

  let items = $state<Attachment[] | null>(null);
  let open = $state<string | null>(null);
  let image = $state<PastedImage | null>(null);
  let note = $state('');

  const keyOf = (item: { kind: string; number: number }) => `${item.kind}:${item.number}`;

  // Read again when the session grows: a paste is only stored once its message has been sent.
  $effect(() => {
    void session.updatedUnix;
    const id = session.id;
    getAttachments(session)
      .then((list) => {
        if (id === session.id) items = list;
      })
      .catch(() => (items = []));
  });

  async function show(item: Attachment) {
    note = '';
    open = open === keyOf(item) && item.kind === 'text' ? null : keyOf(item);
    if (item.kind !== 'image') return;
    image = null;
    image = await getPastedImage(session, item.number).catch(() => null);
    if (!image) note = 'That image could not be read from the session file.';
  }

  $effect(() => {
    if (!wanted || !items) return;
    const item = items.find((i) => keyOf(i) === keyOf(wanted));
    if (item) void show(item);
    else {
      open = null;
      note = `${wanted.kind === 'image' ? 'Image' : 'Pasted text'} #${wanted.number} is not saved yet. Claude Code stores pasted items when the message is sent.`;
    }
  });
</script>

<section aria-busy={!items}>
  <p class="note">What you pasted into this session's prompts. The terminal shows these only as placeholders; click one there, or here, to see it.</p>
  {#if note}<p class="note warn" role="status">{note}</p>{/if}
  {#each items ?? [] as item (keyOf(item))}
    <button class="item" aria-expanded={open === keyOf(item)} onclick={() => show(item)}>
      <span class="tag {item.kind}">{item.kind === 'image' ? 'Image' : 'Text'}</span>
      <span class="name">#{item.number}</span>
      <span class="meta">{item.kind === 'image' ? item.mime?.replace('image/', '') : `${item.text?.split('\n').length ?? 0} lines`}</span>
    </button>
    {#if open === keyOf(item)}
      {#if item.kind === 'text'}
        <pre>{item.text}</pre>
      {:else if image}
        <img src="data:{image.mime};base64,{image.data}" alt="Pasted image {item.number}" />
      {:else if !note}
        <p class="note">Loading…</p>
      {/if}
    {/if}
  {:else}
    {#if items}<p class="note">Nothing has been pasted in this session.</p>{/if}
  {/each}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 14px;
  }

  .note {
    margin: 0 0 4px;
    font-size: 12px;
    color: var(--text-3);
  }

  .warn {
    color: var(--warning-text);
  }

  .item {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 6px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-1);
    text-align: left;
  }

  .item:hover,
  .item[aria-expanded='true'] {
    background: var(--surface-3);
  }

  .tag {
    flex: none;
    width: 44px;
    font-size: 11.5px;
    color: var(--accent-text);
  }

  .tag.text {
    color: var(--text-3);
  }

  .name {
    flex: 1;
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .meta {
    font-size: 11.5px;
    color: var(--text-3);
  }

  pre {
    max-height: 320px;
    margin: 0 0 6px;
    padding: 8px 10px;
    overflow: auto;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
    background: var(--surface-inset);
    font-family: var(--font-mono);
    font-size: 12px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  img {
    max-width: 100%;
    margin-bottom: 6px;
    border: 1px solid var(--border-subtle);
    border-radius: 6px;
  }
</style>
