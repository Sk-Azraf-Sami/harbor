<script lang="ts">
  import { untrack } from 'svelte';

  import type { Folder, Session } from '@harbor/bindings';
  import { Splitter } from '@harbor/ui';

  import DetailsPanel from '../features/details/DetailsPanel.svelte';
  import ConfigPage from '../features/config/ConfigPage.svelte';
  import SchedulePage from '../features/schedule/SchedulePage.svelte';
  import MemoryPage from '../features/memory/MemoryPage.svelte';
  import SettingsPage from '../features/settings/SettingsPage.svelte';
  import UsagePage from '../features/usage/UsagePage.svelte';
  import NewSessionDialog from '../features/new-session/NewSessionDialog.svelte';
  import { createdSession, type NewSessionForm } from '../features/new-session/form';
  import { repositories } from '../features/sessions/views';
  import type { Command } from '../features/palette/commands';
  import Palette from '../features/palette/Palette.svelte';
  import DiffView from '../features/preview/DiffView.svelte';
  import ImageView from '../features/preview/ImageView.svelte';
  import CompactBanner from '../features/sessions/CompactBanner.svelte';
  import SessionHeader from '../features/sessions/SessionHeader.svelte';
  import SessionList from '../features/sessions/SessionList.svelte';
  import { activity, applyView, mergeSessions, type View, viewTitle } from '../features/sessions/views';
  import SearchPanel from '../features/search/SearchPanel.svelte';
  import ResumeBar from '../features/terminal/ResumeBar.svelte';
  import Terminal from '../features/terminal/Terminal.svelte';
  import Transcript from '../features/transcript/Transcript.svelte';
  import { createFolder, deleteFolder, listFolders, moveSession, renameFolder } from '../lib/api/folders';
  import { deleteSession, listSessions, renameSession, setArchived, setPinned } from '../lib/api/sessions';
  import AskDialog from '../lib/components/AskDialog.svelte';
  import ContextMenu from '../lib/components/ContextMenu.svelte';
  import { SLASH_COMMANDS, type SlashCommand } from '../lib/commands';
  import { attention, sweep } from '../lib/stores/attention.svelte';
  import { type MenuItem, openMenu } from '../lib/stores/menu.svelte';
  import { openShell as shellStarter, resumeSession, startSession } from '../lib/api/terminal';
  import { layout, LAYOUT_DEFAULTS, saveLayout } from '../lib/stores/layout.svelte';
  import { isImage } from '../lib/utils/format';
  import { matchShortcut, shortcutList } from '../lib/shortcuts';
  import {
    closeTab,
    endSession,
    openFork,
    openLaunch,
    openPage,
    openSession,
    openShell as newShellTab,
    type PageId,
    type Tab,
    resume,
    saveTabs,
    sessionOf,
    tabs,
  } from '../lib/stores/tabs.svelte';
  import { listScripts, runAutomation, runScript } from '../lib/api/automation';
  import { closeWindow, onCloseRequest, onSessionLink, setSystemTheme, setZoom } from '../lib/api/client';
  import { getLiveStatus, notify } from '../lib/api/live';
  import { getPlanStatus } from '../lib/api/plan';
  import { plan } from '../lib/stores/plan.svelte';
  import { takeDueSchedules } from '../lib/api/schedules';
  import { LIVE_LABELS, live, setLive } from '../lib/stores/live.svelte';
  import { models } from '../lib/stores/models.svelte';
  import { fontStack, MONO_FALLBACK, UI_FALLBACK } from '../lib/utils/fonts';
  import { saveSettings, settings } from '../lib/stores/settings.svelte';
  import { sendToTerminal } from '../lib/stores/terminals';
  import themes from '@harbor/tokens/themes.json';
  import CloseDialog from './CloseDialog.svelte';
  import Rail from './Rail.svelte';
  import Sidebar from './Sidebar.svelte';
  import StatusBar from './StatusBar.svelte';
  import TabBar from './TabBar.svelte';
  import TitleBar from './TitleBar.svelte';

  let sessions = $state<Session[]>([]);
  let error = $state('');
  let view = $state<View>(untrack(() => $state.snapshot(layout.view)) as View);
  $effect(() => {
    layout.view = $state.snapshot(view);
  });
  let creating = $state(false);
  let workWidth = $state(0);
  // With too little room for both, the transcript or terminal wins and the details step aside.
  const DETAILS_NEED_PX = 640;
  const detailsFit = $derived(workWidth === 0 || workWidth >= DETAILS_NEED_PX);
  let closing = $state(false);
  // The one question on screen: a new name for a session, or whether to delete one.
  let asking = $state<{ kind: 'rename' | 'delete'; session: Session } | { kind: 'command'; command: SlashCommand } | null>(null);
  let scripts = $state<string[]>([]);
  // Session ids that existed when each new-session tab was opened, to tell afterwards which one it created.
  const knownAtLaunch = new Map<string, Set<string>>();
  let folders = $state<Folder[]>([]);
  let lastSessionId = $state<string | null>(null);
  let paletteOpen = $state(false);
  let focus = $state<{ sessionId: string; prompt: number } | null>(null);
  let preview = $state<{ sessionId: string; file: string } | null>(null);

  const byId = $derived(new Map(sessions.map((s) => [s.id, s])));
  const activeTab = $derived(tabs.items.find((t) => t.key === tabs.active) ?? null);
  const selected = $derived(byId.get(sessionOf(activeTab) ?? '') ?? null);
  const hasTerminal = (tab: Tab) =>
    tab.kind === 'launch' ||
    tab.kind === 'shell' ||
    (tab.kind === 'fork' && byId.has(tab.sessionId)) ||
    (tab.kind === 'session' && tabs.live.includes(tab.sessionId) && byId.has(tab.sessionId));
  const besideTab = $derived(
    tabs.beside !== tabs.active && activeTab?.kind !== 'page' ? (tabs.items.find((t) => t.key === tabs.beside) ?? null) : null,
  );
  // A new or forked terminal that has turned into a session is live for as long as its tab is open.
  const isLive = $derived(selected !== null && (activeTab?.kind !== 'session' || tabs.live.includes(selected.id)));
  const previewFile = $derived(selected && preview?.sessionId === selected.id ? preview.file : null);

  const lastSession = $derived.by(() => {
    const open = tabs.items.filter((t) => t.kind === 'session');
    const id = lastSessionId ?? open.at(-1)?.sessionId;
    return id ? (byId.get(id) ?? null) : null;
  });

  // Pages such as Memory are about a project, so they follow the session looked at most recently.
  $effect(() => {
    if (selected) lastSessionId = selected.id;
  });

  const linked = new URLSearchParams(location.search).get('session');
  if (linked) openSession(linked);
  // `?page=usage` opens a page straight away; used for documentation screenshots.
  const startPage = new URLSearchParams(location.search).get('page');
  if (startPage && ['usage', 'memory', 'config', 'schedule', 'settings'].includes(startPage)) openPage(startPage as PageId);

  /** Reads the session list again. Sessions that did not change keep their place, so open panels stay as they are. */
  async function refresh() {
    try {
      sessions = mergeSessions(sessions, await listSessions());
    } catch (e) {
      error = String(e);
    }
  }

  // Token counts and context grow while a session runs, in Harbor or in any other terminal.
  const REFRESH_MS = 5_000;

  $effect(() => {
    const timer = setInterval(() => document.visibilityState === 'visible' && void refresh(), REFRESH_MS);
    return () => clearInterval(timer);
  });

  $effect(() => {
    // Run once at start. Untracked, or reading the list inside would make every change to it start this again.
    untrack(() => void refresh());
    listFolders()
      .then((list) => {
        folders = list;
        // A remembered folder may have been deleted since.
        if (view.kind === 'folder' && !list.some((f) => f.id === (view as { id: number }).id)) view = { kind: 'all' };
      })
      .catch((e) => (error = String(e)));
    listScripts()
      .then((list) => (scripts = list))
      .catch(() => (scripts = []));
  });

  const LIVE_CHECK_MS = 2_000;

  $effect(() => {
    const check = async () => {
      const changed = setLive(await getLiveStatus().catch(() => []));
      plan.status = await getPlanStatus().catch(() => plan.status);
      // A session that just stopped or asked for something has new numbers to show.
      if (changed.length) void refresh();
      if (!settings.notify || document.hasFocus()) return;
      for (const status of changed) {
        const title = byId.get(status.sessionId)?.title ?? 'A session';
        void notify(`${LIVE_LABELS[status.state]}: ${title}`, status.message ?? '').catch(() => {});
      }
    };
    void check();
    const timer = setInterval(check, LIVE_CHECK_MS);
    return () => clearInterval(timer);
  });

  // How often the clock is checked for schedules; a prompt starts at most this long after its time.
  const SCHEDULE_CHECK_MS = 30_000;
  let scheduleStamp = $state(0);

  $effect(() => {
    const check = async () => {
      try {
        const due = await takeDueSchedules();
        for (const s of due) {
          const form = { cwd: s.cwd, model: s.model, prompt: s.prompt, addDirs: [], worktreeBranch: null, folderId: null };
          launch(form, s.name);
        }
        if (due.length) scheduleStamp += 1;
      } catch (e) {
        error = `Schedules could not be checked: ${e}`;
      }
    };
    void check();
    const timer = setInterval(check, SCHEDULE_CHECK_MS);
    return () => clearInterval(timer);
  });

  $effect(() => {
    // With the question switched off the window closes at once, as any other would.
    // Asking to close a second time, with the question already up, closes: the window must never get stuck open.
    const stop = onCloseRequest(() => (settings.confirmClose && !closing ? (closing = true) : void closeWindow()));
    return () => void stop.then((off) => off());
  });

  $effect(() => {
    const stop = onSessionLink(openSession);
    return () => void stop.then((off) => off());
  });

  $effect(() => {
    models.used = [...new Set(sessions.map((s) => s.model ?? '').filter(Boolean))];
  });

  $effect(() => {
    const mode = themes.find((t) => t.id === layout.theme)?.mode === 'light' ? 'light' : 'dark';
    void setSystemTheme(mode).catch(() => {});
  });

  $effect(() => saveLayout($state.snapshot(layout)));
  $effect(() => void setZoom(layout.zoom).catch(() => {}));
  $effect(() => saveSettings($state.snapshot(settings)));
  $effect(() => saveTabs($state.snapshot(tabs.items), tabs.active));

  // Below this window width the terminal, a diff and the details cannot all stay readable side by side.
  const ROOMY_WIDTH = 1600;

  function openPreview(sessionId: string, file: string) {
    preview = { sessionId, file };
    if (window.innerWidth < ROOMY_WIDTH) layout.detailsOpen = false;
  }

  const actions: Record<string, [string, () => void]> = {
    'new-session': ['New session', () => (creating = true)],
    shell: ['New shell tab', () => newShellTab(selected?.cwd ?? null)],
    search: ['Search transcripts', () => ((layout.listOpen = true), (view = { kind: 'search' }))],
    usage: ['Open token usage', () => openPage('usage')],
    memory: ['Open memory', () => openPage('memory')],
    config: ['Open configuration', () => openPage('config')],
    schedule: ['Open schedule', () => openPage('schedule')],
    settings: ['Open settings', () => openPage('settings')],
    sidebar: ['Toggle sidebar', () => (layout.sidebarOpen = !layout.sidebarOpen)],
    list: ['Toggle session list', () => (layout.listOpen = !layout.listOpen)],
    details: ['Toggle session details', () => (layout.detailsOpen = !layout.detailsOpen)],
    focus: ['Toggle focus mode', () => (layout.focus = !layout.focus)],
  };

  const shortcutLabels = $derived<Record<string, string>>(
    Object.fromEntries(shortcutList(settings.keys).map((s) => [s.id, s.keys])),
  );

  const commands = $derived<Command[]>([
    ...sessions.map((s) => ({
      id: `session:${s.id}`,
      group: 'Sessions' as const,
      label: s.title ?? 'Untitled session',
      run: () => openSession(s.id),
    })),
    ...Object.entries(actions).map(([id, [label, run]]) => ({
      id: `action:${id}`,
      group: 'Actions' as const,
      label,
      hint: shortcutLabels[id],
      run,
    })),
    ...scripts.map((name) => ({
      id: `script:${name}`,
      group: 'Scripts' as const,
      label: `Run script: ${name}`,
      run: () => void runScript(name, contextOf(selected)).catch((e) => (error = String(e))),
    })),
    ...themes.map((t) => ({
      id: `theme:${t.id}`,
      group: 'Themes' as const,
      label: `Theme: ${t.name}`,
      run: () => (layout.theme = t.id),
    })),
  ]);

  function shortcut(event: KeyboardEvent) {
    const hit = matchShortcut(event, settings.keys);
    if (!hit) return;
    // Stopped here, in the capture phase, so the terminal never sees a key Harbor has taken.
    event.preventDefault();
    event.stopPropagation();
    if (hit.id === 'palette') paletteOpen = !paletteOpen;
    else if (hit.id === 'tab') tabs.active = tabs.items[hit.index]?.key ?? tabs.active;
    else actions[hit.id][1]();
  }

  const contextOf = (session: Session | null) => ({ session: session?.id ?? null, cwd: session?.cwd ?? null });

  /** Runs the user's own command for a terminal starting or ending. A failing command never blocks the session. */
  function automate(event: 'start' | 'end', session: Session | null) {
    const command = event === 'start' ? settings.automations.onStart : settings.automations.onEnd;
    void runAutomation(command, event, contextOf(session)).catch((e) => (error = `Automation failed: ${e}`));
  }

  function resumeLive(session: Session) {
    resume(session.id);
    automate('start', session);
  }

  function ended(sessionId: string) {
    endSession(sessionId);
    automate('end', byId.get(sessionId) ?? null);
  }

  /** A new or forked session has ended, so the list is read again to show the file Claude Code wrote. */
  /** Starts a new session's terminal and remembers which sessions existed, to spot the one it creates. */
  function launch(form: NewSessionForm, title?: string) {
    openLaunch(form, title);
    if (tabs.active) knownAtLaunch.set(tabs.active, new Set(sessions.map((s) => s.id)));
  }

  function fork(session: Session) {
    openFork(session.id, session.title ?? 'Untitled session');
    if (tabs.active) knownAtLaunch.set(tabs.active, new Set(sessions.map((s) => s.id)));
  }

  // Claude Code writes a new session's file a moment after it starts. Once that file shows up in the list,
  // the terminal's tab becomes that session: title, details and menus appear without reopening Harbor.
  $effect(() => {
    for (const tab of tabs.items) {
      if ((tab.kind !== 'launch' && tab.kind !== 'fork') || tab.adopted) continue;
      const before = knownAtLaunch.get(tab.key);
      if (!before) continue;
      const origin = tab.kind === 'launch' ? tab.form : { cwd: byId.get(tab.sessionId)?.cwd ?? '', worktreeBranch: null };
      const made = createdSession(before, sessions, origin);
      if (!made) continue;
      tab.adopted = made.id;
      const folder = tab.kind === 'launch' ? tab.form.folderId : null;
      if (folder !== null) void mark(moveSession(made.id, folder), () => (made.folderId = folder));
    }
  });

  /** A new or forked session's terminal has ended: its tab goes back to being a saved session. */
  async function finished(key: string) {
    const adopted = sessionOf(tabs.items.find((t) => t.key === key));
    knownAtLaunch.delete(key);
    closeTab(key);
    await refresh();
    if (adopted && byId.has(adopted)) openSession(adopted);
  }

  /** Saves a mark, then shows it; a failed save leaves the screen as it was. */
  async function mark<T>(save: Promise<T>, apply: (saved: T) => unknown) {
    try {
      await apply(await save);
    } catch (e) {
      error = String(e);
    }
  }

  const pin = (session: Session, pinned: boolean) => mark(setPinned(session.id, pinned), () => (session.pinned = pinned));
  const archive = (session: Session, archived: boolean) =>
    mark(setArchived(session.id, archived), () => (session.archived = archived));
  const move = (session: Session, folder: number | null) =>
    mark(moveSession(session.id, folder), () => (session.folderId = folder));

  const byName = (a: Folder, b: Folder) => a.name.localeCompare(b.name);
  const addFolder = (name: string) =>
    mark(createFolder(name), (made) => (folders = [...folders, made].sort(byName)));
  const nameFolder = (id: number, name: string) =>
    mark(renameFolder(id, name), () => (folders = folders.map((f) => (f.id === id ? { ...f, name } : f)).sort(byName)));
  const removeFolder = (id: number) =>
    mark(deleteFolder(id), () => {
      folders = folders.filter((f) => f.id !== id);
      for (const s of sessions) if (s.folderId === id) s.folderId = null;
      if (view.kind === 'folder' && view.id === id) view = { kind: 'all' };
    });

  function sessionMenu(event: MouseEvent, session: Session) {
    const running = tabs.live.includes(session.id);
    const items: MenuItem[] = [
      { label: 'Open', run: () => openSession(session.id) },
      { label: 'Fork into a copy', run: () => fork(session) },
      { label: session.pinned ? 'Unpin' : 'Pin', run: () => void pin(session, !session.pinned), divider: true },
      { label: 'Rename…', run: () => (asking = { kind: 'rename', session }) },
      { label: session.archived ? 'Unarchive' : 'Archive', run: () => void archive(session, !session.archived) },
      ...folders.map((f, i) => ({
        label: `Move to ${f.name}`,
        hint: session.folderId === f.id ? 'here now' : undefined,
        disabled: session.folderId === f.id,
        divider: i === 0,
        run: () => void move(session, f.id),
      })),
      ...(session.folderId !== null ? [{ label: 'Take out of its folder', run: () => void move(session, null) }] : []),
      { label: 'Copy session ID', run: () => void navigator.clipboard.writeText(session.id).catch(() => {}), divider: true },
      { label: 'Delete…', danger: true, disabled: running, hint: running ? 'running' : undefined, run: () => (asking = { kind: 'delete', session }), divider: true },
    ];
    openMenu(event, items);
  }

  // Set by clicking a placeholder in a terminal; a new object each time, so the same one can be asked for twice.
  let wantedPaste = $state<{ kind: 'image' | 'text'; number: number } | null>(null);

  function showPasted(kind: 'image' | 'text', number: number) {
    layout.detailsOpen = true;
    layout.detailsTab = 'pasted';
    wantedPaste = { kind, number };
  }

  /** Types a slash command into the open session's terminal, asking first when it cannot be undone. */
  function runCommand(value: string, confirmed = false) {
    const command = SLASH_COMMANDS.find((c) => c.value === value);
    if (!command || !activeTab) return;
    if (command.confirm && !confirmed) asking = { kind: 'command', command };
    else sendToTerminal(activeTab.key, `${command.value}\r`);
  }

  // Terminals are checked once a second for having gone quiet after a stretch of work.
  $effect(() => {
    const timer = setInterval(() => {
      for (const key of sweep()) {
        const tab = tabs.items.find((t) => t.key === key);
        if (!tab) continue;
        const looking = document.hasFocus() && tabs.active === key;
        if (looking) continue;
        if (!attention.waiting.includes(key)) attention.waiting.push(key);
        const id = sessionOf(tab);
        const title = (id && byId.get(id)?.title) || ('title' in tab ? tab.title : 'A session');
        if (settings.notify && !document.hasFocus()) void notify(`Waiting for you: ${title}`, 'Claude has finished or needs an answer.').catch(() => {});
      }
    }, 1000);
    return () => clearInterval(timer);
  });

  // Looking at a tab clears its mark.
  $effect(() => {
    const key = tabs.active;
    if (key && attention.waiting.includes(key)) attention.waiting = attention.waiting.filter((k) => k !== key);
  });

  async function remove(session: Session) {
    await mark(deleteSession(session), () => {
      closeTab(`session:${session.id}`);
      sessions = sessions.filter((s) => s.id !== session.id);
    });
  }

  // The list is read again because clearing a name brings back a title only the backend knows.
  const rename = (session: Session, title: string) =>
    mark(renameSession(session.id, title), async () => (sessions = await listSessions()));
</script>

{#snippet besideHead(tab: Tab)}
  <header class="beside">
    <span>{tab.kind === 'session' ? (byId.get(tab.sessionId)?.title ?? 'Untitled session') : tab.title}</span>
    <button title="Stop showing this tab beside the other" onclick={() => (tabs.beside = null)}>Close split</button>
  </header>
{/snippet}

<!-- The webview's own right-click menu is drawn by the system and ignores the theme. It is kept only in
     text fields, where Cut, Copy and Paste are worth having. -->
<svelte:window
  onkeydowncapture={shortcut}
  oncontextmenu={(e) => {
    if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) e.preventDefault();
  }}
/>

<div
  class="app th-{layout.theme}"
  class:compact={layout.density === 'compact'}
  style:--font-ui={fontStack(layout.uiFont, UI_FALLBACK)}
  style:--font-mono={fontStack(layout.monoFont, MONO_FALLBACK)}
  style:color-scheme={themes.find((t) => t.id === layout.theme)?.mode ?? 'dark'}
>
  <TitleBar keys={shortcutLabels} detailsCrowdedOut={!detailsFit} onpalette={() => (paletteOpen = true)} />
  <div class="body">
  {#if layout.focus}
    <!-- Focus mode shows no navigation at all. -->
  {:else if layout.sidebarOpen}
    <Sidebar
      {sessions}
      {folders}
      {view}
      oncreatefolder={addFolder}
      onrenamefolder={nameFolder}
      ondeletefolder={removeFolder}
      onview={(next) => (view = next)}
      onpage={openPage}
      onnew={() => (creating = true)}
      openPage={activeTab?.kind === 'page' ? activeTab.page : null}
    />
  {:else}
    <Rail
      {view}
      openPage={activeTab?.kind === 'page' ? activeTab.page : null}
      onview={(next) => ((layout.listOpen = true), (view = next))}
      onpage={openPage}
      onnew={() => (creating = true)}
      onexpand={() => (layout.sidebarOpen = true)}
    />
  {/if}
  {#if layout.listOpen && !layout.focus}
    <aside class:wide={!layout.mainOpen} style:width="{layout.listWidth}px">
      {#if view.kind === 'search'}
        <SearchPanel onopen={openSession} />
      {:else}
        <SessionList
          title={viewTitle(view, folders)}
          sessions={view.kind === 'activity' ? activity(sessions, live.bySession) : applyView(sessions, view)}
          ungrouped={view.kind === 'activity'}
          selectedId={selected?.id ?? null}
          onselect={openSession}
          onmenu={sessionMenu}
        />
      {/if}
    </aside>
    <Splitter
      label="Resize session list"
      value={layout.listWidth}
      min={220}
      max={480}
      reset={LAYOUT_DEFAULTS.listWidth}
      onchange={(w) => (layout.listWidth = w)}
    />
  {/if}

  <main hidden={!layout.mainOpen && !layout.focus}>
    <div class="tabrow"><TabBar {sessions} shellFolder={selected?.cwd ?? null} onnew={() => (creating = true)} /></div>
    {#if error}<p role="alert">{error}</p>{/if}

    {#if selected}
      <SessionHeader
        session={selected}
        live={isLive}
        onpin={(pinned) => pin(selected, pinned)}
        onarchive={(archived) => archive(selected, archived)}
        onrename={(title) => rename(selected, title)}
        oncommand={runCommand}
        {folders}
        onmove={(folder) => move(selected, folder)}
      />
    {/if}

    {#if selected && activeTab}
      <CompactBanner session={selected} live={isLive} oncompact={() => sendToTerminal(activeTab.key, '/compact\r')} />
    {/if}

    <div class="work" bind:clientWidth={workWidth}>
      <div class="pane">
        <!-- Terminals stay mounted while hidden or moved beside another tab, so their programs keep running. -->
        {#each tabs.items as tab (tab.key)}
          {@const active = tab.key === tabs.active}
          {@const second = tab.key === besideTab?.key}
          {#if hasTerminal(tab)}
            <div class="term" class:second hidden={!active && !second}>
              {#if second}{@render besideHead(tab)}{/if}
              {#if tab.kind === 'launch'}
                <Terminal name={tab.key} onpasted={showPasted} start={startSession(tab.form)} {active} onexit={() => finished(tab.key)} />
              {:else if tab.kind === 'shell'}
                <Terminal name={tab.key} onpasted={showPasted} start={shellStarter(tab.cwd)} {active} onexit={() => closeTab(tab.key)} />
              {:else if tab.kind === 'fork'}
                <Terminal
                  name={tab.key} onpasted={showPasted}
                  start={resumeSession(byId.get(tab.sessionId)!, true)}
                  {active}
                  onexit={() => finished(tab.key)}
                />
              {:else if tab.kind === 'session'}
                <Terminal
                  name={tab.key} onpasted={showPasted}
                  start={resumeSession(byId.get(tab.sessionId)!)}
                  {active}
                  onexit={() => ended(tab.sessionId)}
                />
              {/if}
            </div>
          {/if}
        {/each}

        {#if !activeTab || !hasTerminal(activeTab)}
          <div class="term">
            {#if activeTab?.kind === 'page'}
              {#if activeTab.page === 'memory'}
                <MemoryPage session={lastSession} />
              {:else if activeTab.page === 'config'}
                <div class="scroll"><ConfigPage session={lastSession} /></div>
              {:else if activeTab.page === 'schedule'}
                <div class="scroll">
                  <SchedulePage folders={repositories(sessions).map((r) => r.cwd)} stamp={scheduleStamp} />
                </div>
              {:else if activeTab.page === 'settings'}
                <div class="scroll"><SettingsPage {folders} projects={repositories(sessions)} /></div>
              {:else}
                <div class="scroll"><UsagePage {sessions} {folders} onopen={openSession} /></div>
              {/if}
            {:else if selected}
              <div class="scroll">
                <Transcript session={selected} focusPrompt={focus?.sessionId === selected.id ? focus.prompt : null} />
              </div>
              <ResumeBar
                session={selected}
                onresume={() => resumeLive(selected)}
                onfork={() => fork(selected)}
              />
            {:else if !activeTab}
              <p class="hint">Pick a session from the list, or press + for a shell.</p>
            {:else if activeTab.kind === 'session' && sessions.length > 0}
              <p class="hint">This session's file is no longer there.</p>
            {/if}
          </div>
        {/if}

        {#if besideTab?.kind === 'session' && !hasTerminal(besideTab)}
          {@const other = byId.get(besideTab.sessionId)}
          <div class="term second">
            {@render besideHead(besideTab)}
            {#if other}<div class="scroll"><Transcript session={other} focusPrompt={null} /></div>{/if}
          </div>
        {/if}
      </div>

      {#if selected && previewFile}
        <Splitter
          label="Resize file preview"
          value={layout.previewWidth}
          min={320}
          max={900}
          direction={-1}
          reset={LAYOUT_DEFAULTS.previewWidth}
          onchange={(w) => (layout.previewWidth = w)}
        />
        <div class="preview" style:width="{layout.previewWidth}px">
          {#if isImage(previewFile)}
            <ImageView session={selected} file={previewFile} onclose={() => (preview = null)} />
          {:else}
            <DiffView session={selected} file={previewFile} onclose={() => (preview = null)} />
          {/if}
        </div>
      {/if}

      {#if selected && layout.detailsOpen && !layout.focus && detailsFit}
        <div class="side">
          <Splitter
            label="Resize session details"
            value={layout.detailsWidth}
            min={220}
            max={480}
            direction={-1}
            reset={LAYOUT_DEFAULTS.detailsWidth}
            onchange={(w) => (layout.detailsWidth = w)}
          />
          <div class="details" style:width="{layout.detailsWidth}px">
            <DetailsPanel
              session={selected}
              openFile={previewFile}
              wantedPaste={wantedPaste}
            onopenfile={(file) => openPreview(selected.id, file)}
              onprompt={(prompt) => (focus = { sessionId: selected.id, prompt })}
            />
          </div>
        </div>
      {/if}
    </div>
    <StatusBar
      {sessions}
      {selected}
      running={tabs.items.filter(hasTerminal).length}
      onusage={() => openPage('usage')}
    />
  </main>
  </div>

  {#if closing}
    <CloseDialog
      running={tabs.items.filter(hasTerminal).length}
      onconfirm={() => void closeWindow()}
      oncancel={() => (closing = false)}
    />
  {/if}

  {#if asking?.kind === 'rename'}
    <AskDialog
      title="Rename session"
      body="Leave it empty to go back to the name Claude Code gave it."
      value={asking.session.title ?? ''}
      placeholder="Session name"
      confirm="Rename"
      onconfirm={(title) => {
        if (asking?.kind === 'rename') void rename(asking.session, title);
        asking = null;
      }}
      oncancel={() => (asking = null)}
    />
  {:else if asking?.kind === 'command'}
    <AskDialog
      title={`Run ${asking.command.value}?`}
      body={asking.command.confirm}
      confirm={`Run ${asking.command.value}`}
      danger
      onconfirm={() => {
        if (asking?.kind === 'command') runCommand(asking.command.value, true);
        asking = null;
      }}
      oncancel={() => (asking = null)}
    />
  {:else if asking?.kind === 'delete'}
    <AskDialog
      title="Delete this session?"
      body={`“${asking.session.title ?? 'Untitled session'}” will be moved to the trash, with its transcript. You can put it back from the trash; Claude Code will not find it until you do.`}
      confirm="Move to trash"
      danger
      onconfirm={() => {
        if (asking?.kind === 'delete') void remove(asking.session);
        asking = null;
      }}
      oncancel={() => (asking = null)}
    />
  {/if}

  <ContextMenu />

  {#if paletteOpen}
    <Palette {commands} onclose={() => (paletteOpen = false)} />
  {/if}

  {#if creating}
    <NewSessionDialog
      folders={repositories(sessions).map((r) => r.cwd)}
      initialFolder={selected?.cwd ?? null}
      groups={folders}
      initialGroup={view.kind === 'folder' ? view.id : null}
      oncreate={(form) => {
        creating = false;
        launch(form);
      }}
      onclose={() => (creating = false)}
    />
  {/if}
</div>

<style>
  .body {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .tabrow {
    display: flex;
    align-items: center;
    flex: none;
    height: 36px;
    padding: 0 6px;
    border-bottom: 1px solid var(--border-subtle);
  }

  aside.wide {
    flex: 1;
    /* The inline width is for the narrow column; with the work area closed the list takes the room. */
    width: auto !important;
  }

  main[hidden] {
    display: none;
  }

  .app {
    /* Visually hidden labels are absolutely placed. Without these two lines one deep inside a long
       transcript sits far below the window and makes the whole page scroll. */
    position: relative;
    overflow: clip;
    display: flex;
    flex-direction: column;
    height: 100%;
    font-family: var(--font-ui);
    color: var(--text-1);
    background: var(--surface-0);
  }

  .app.compact {
    --row-pad: 4px 10px;
    --nav-h: 24px;
  }

  aside {
    flex: none;
    min-height: 0;
  }

  .preview,
  .details {
    flex: 0 1 auto;
    min-width: 220px;
    min-height: 0;
  }

  main {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .side {
    display: flex;
    flex: 0 1 auto;
    min-width: 0;
    min-height: 0;
  }


  .work {
    display: flex;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .pane,
  .term {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 280px;
    min-height: 0;
  }

  .term[hidden] {
    display: none;
  }

  .pane {
    flex-direction: row;
  }

  .second {
    order: 1;
    border-left: 1px solid var(--border-subtle);
  }

  .beside {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
    height: 30px;
    padding: 0 8px 0 14px;
    border-bottom: 1px solid var(--border-subtle);
    font-size: 12px;
    color: var(--text-2);
  }

  .beside span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .beside button {
    flex: none;
    height: 22px;
    padding: 0 7px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    font-size: 11.5px;
    color: var(--text-3);
  }

  .beside button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }

  .scroll {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .hint,
  [role='alert'] {
    margin: 0;
    padding: 20px 24px;
  }

  .hint {
    color: var(--text-3);
  }

  [role='alert'] {
    color: var(--danger-text);
  }
</style>
