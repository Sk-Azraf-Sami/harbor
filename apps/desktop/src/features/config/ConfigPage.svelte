<script lang="ts">
  import type { ClaudeConfig, Scope, Session } from '@harbor/bindings';

  import { getConfig } from '../../lib/api/sessions';
  import { repoName } from '../../lib/utils/format';

  let { session }: { session: Session | null } = $props();

  let config = $state<ClaudeConfig | null>(null);
  let error = $state('');

  $effect(() => {
    const wanted = session?.id ?? null;
    config = null;
    getConfig(session)
      .then((found) => {
        if (wanted === (session?.id ?? null)) config = found;
      })
      .catch((e) => (error = String(e)));
  });

  const where = (scope: Scope) => (scope === 'central' ? 'Everywhere' : session ? repoName(session.cwd) : 'Project');
</script>

<div class="page">
  <header>
    <h1>Configuration</h1>
    <p>
      What Claude Code is set up with, read from its settings files. Harbor shows this and never changes it.
      {session ? `Project settings are those of ${repoName(session.cwd)}.` : 'Open a session to also see its project settings.'}
    </p>
  </header>

  {#if error}
    <p role="alert">{error}</p>
  {:else if !config}
    <p class="note">Reading settings…</p>
  {:else}
    <section>
      <h2>MCP servers <span class="count">{config.mcp.length}</span></h2>
      <p class="note">Tools Claude can reach. Keys and environment values are not read.</p>
      {#each config.mcp as server (server.scope + server.name)}
        <div class="row">
          <span class="name">{server.name}</span>
          <span class="tag">{server.transport}</span>
          <code title={server.target}>{server.target}</code>
          <span class="scope">{where(server.scope)}</span>
        </div>
      {:else}
        <p class="note">None configured.</p>
      {/each}
    </section>

    <section>
      <h2>Hooks <span class="count">{config.hooks.length}</span></h2>
      <p class="note">Commands Claude Code runs by itself when something happens.</p>
      {#each config.hooks as hook, i (i)}
        <div class="row">
          <span class="name">{hook.event}</span>
          <span class="tag">{hook.matcher ?? 'always'}</span>
          <code title={hook.command}>{hook.command}</code>
          <span class="scope">{where(hook.scope)}</span>
        </div>
      {:else}
        <p class="note">None configured.</p>
      {/each}
    </section>

    <section>
      <h2>Permission rules <span class="count">{config.permissions.length}</span></h2>
      <p class="note">What Claude may do without asking, must ask about, or may never do.</p>
      {#each config.permissions as rule, i (i)}
        <div class="row">
          <span class="name {rule.kind}">{rule.kind}</span>
          <code class="wide" title={rule.rule}>{rule.rule}</code>
          <span class="scope">{where(rule.scope)}</span>
        </div>
      {:else}
        <p class="note">None configured.</p>
      {/each}
    </section>
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 940px;
    padding: 22px 26px 28px;
  }

  h1 {
    margin: 0 0 2px;
    font-size: 18px;
    font-weight: 550;
  }

  header p,
  .note {
    margin: 0;
    color: var(--text-2);
  }

  .note {
    font-size: 12px;
    color: var(--text-3);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 14px;
    border: 1px solid var(--border-subtle);
    border-radius: 10px;
    background: var(--surface-2);
  }

  h2 {
    margin: 0;
    font-size: inherit;
    font-weight: 550;
  }

  .count {
    padding-left: 4px;
    font-size: 11.5px;
    font-weight: 400;
    color: var(--text-3);
  }

  .row {
    display: grid;
    grid-template-columns: 150px 90px minmax(0, 1fr) auto;
    gap: 10px;
    align-items: center;
    min-height: 28px;
    border-top: 1px solid var(--border-subtle);
  }

  .row:has(.wide) {
    grid-template-columns: 150px minmax(0, 1fr) auto;
  }

  .name {
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .allow {
    color: var(--success-text);
  }

  .ask {
    color: var(--warning-text);
  }

  .deny {
    color: var(--danger-text);
  }

  .tag,
  .scope {
    overflow: hidden;
    font-size: 11.5px;
    color: var(--text-3);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  code {
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  [role='alert'] {
    margin: 0;
    color: var(--danger-text);
  }

  .page {
    container-type: inline-size;
  }

  /* Too narrow for four columns: the name and where it applies stay on top, the long text goes underneath. */
  @container (max-width: 620px) {
    .row,
    .row:has(.wide) {
      grid-template-columns: minmax(0, 1fr) auto auto;
      padding: 4px 0;
    }

    .row code {
      grid-column: 1 / -1;
      grid-row: 2;
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }
</style>
