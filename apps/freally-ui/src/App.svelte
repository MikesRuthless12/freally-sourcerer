<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import MenuBar from "./components/menu/MenuBar.svelte";
  import SearchBar from "./components/search-bar/SearchBar.svelte";
  import RefineBar from "./components/search-bar/RefineBar.svelte";
  import QuickFiltersPalette from "./components/filters/QuickFiltersPalette.svelte";
  import ResultList from "./components/results/ResultList.svelte";
  import StatusBar from "./components/statusbar/StatusBar.svelte";
  import FirstRunWizard from "./components/wizard/FirstRunWizard.svelte";
  import OrganizeBookmarksDialog from "./components/bookmarks/OrganizeBookmarksDialog.svelte";
  import OrganizeMacrosDialog from "./components/dialogs/OrganizeMacrosDialog.svelte";
  import SnapshotsDialog from "./components/dialogs/SnapshotsDialog.svelte";
  import MonitorsDialog from "./components/dialogs/MonitorsDialog.svelte";
  import AboutDialog from "./components/dialogs/AboutDialog.svelte";
  import BulkRenameDialog from "./components/dialogs/BulkRenameDialog.svelte";
  import IndexHealthDialog from "./components/dialogs/IndexHealthDialog.svelte";
  import PermissionHealthDialog from "./components/dialogs/PermissionHealthDialog.svelte";
  import ConnectEndpointDialog from "./components/dialogs/ConnectEndpointDialog.svelte";
  import AnnotationDialogs from "./components/dialogs/AnnotationDialogs.svelte";
  import SettingsDialog from "./components/settings/SettingsDialog.svelte";
  import ToastHost from "./components/ToastHost.svelte";
  import TooltipLayer from "./components/kit/TooltipLayer.svelte";
  import ResultContextMenu from "./components/results/ResultContextMenu.svelte";
  import HitViewer from "./components/preview/HitViewer.svelte";
  import QuickLook from "./components/preview/QuickLook.svelte";
  import HoverPeek from "./components/preview/HoverPeek.svelte";
  import { bootstrap } from "./lib/bootstrap";
  import { dialogsStore } from "./lib/stores/dialogs.svelte";
  import CrashBanner from "./components/CrashBanner.svelte";
  import { crashStore } from "./lib/stores/report.svelte";
  import { checkOnLaunch } from "./lib/stores/updates.svelte";
  import { settingsStore } from "./lib/stores/settings.svelte";
  import { queryStore } from "./lib/stores/query.svelte";
  import { quickLookStore } from "./lib/stores/quicklook.svelte";

  onMount(() => {
    void bootstrap();
    // "Report this" (owner, 2026-10-01) — if the last run left a crash
    // behind, the banner offers to report it. An offer, not a send:
    // Report opens the signed report page, where the person decides.
    //
    // Runs alongside bootstrap rather than after it: the banner only
    // needs the window, which `onMount` already guarantees, and waiting
    // for the daemon to boot would leave a crash unacknowledged for the
    // ten-odd seconds a canonical-store replay takes. `refresh` never
    // rejects: a reporter that breaks the app it reports on is worse than
    // one that stays quiet.
    void (async () => {
      const crash = await crashStore.refresh();
      // TASK-UP1 — the launch check, which stands down while a crash is
      // being offered. Being asked to update by the app that just crashed
      // on you, before it acknowledges the crash, reads as the app
      // ignoring what happened.
      await checkOnLaunch(crash !== null);
    })();
  });

  // Live "always on top" effect: re-applies on every settings change AND
  // every keystroke when in "while_searching" mode. Survives reloads
  // because settingsStore is hydrated before the first effect run.
  $effect(() => {
    const mode = settingsStore.state.on_top;
    const hasQuery = queryStore.source.trim().length > 0;
    const target =
      mode === "always" ? true : mode === "while_searching" ? hasQuery : false;
    getCurrentWindow()
      .setAlwaysOnTop(target)
      .catch((e) => console.warn("[app] setAlwaysOnTop failed:", e));
  });

  // Mirror selected view-panel toggles to <body data-*> attributes so
  // CSS in ResultRow.svelte / ResultList.svelte can react without each
  // component owning its own settings subscription.
  $effect(() => {
    if (typeof document === "undefined") return;
    const s = settingsStore.state as unknown as Record<string, unknown>;
    const body = document.body;
    body.dataset.alternateRows = String(s.alternate_row_color === true);
    body.dataset.rowMouseover = String(s.show_row_mouseover !== false);
    body.dataset.showTooltips = String(s.show_tooltips !== false);
    body.dataset.showLufsBadges = String(s.show_lufs_codec_length_badges !== false);
    body.dataset.showSimilarityScore = String(s.show_minhash_similarity_score !== false);
  });
</script>

<div class="app">
  <MenuBar />
  <CrashBanner />
  <SearchBar />
  <RefineBar />
  <QuickFiltersPalette />
  <ResultList />
  <StatusBar />
</div>

<FirstRunWizard />
<OrganizeBookmarksDialog
  open={dialogsStore.active === "organize_bookmarks"}
  onClose={() => dialogsStore.close()}
/>
<OrganizeMacrosDialog open={dialogsStore.active === "organize_macros"} onClose={() => dialogsStore.close()} />
<SnapshotsDialog open={dialogsStore.active === "snapshots"} onClose={() => dialogsStore.close()} />
<MonitorsDialog open={dialogsStore.active === "monitors"} onClose={() => dialogsStore.close()} />
<AboutDialog
  open={dialogsStore.active === "about"}
  onClose={() => dialogsStore.close()}
/>
<SettingsDialog
  open={dialogsStore.active === "settings"}
  onClose={() => dialogsStore.close()}
/>
<ConnectEndpointDialog
  open={dialogsStore.active === "connect_endpoint"}
  onClose={() => dialogsStore.close()}
/>
<BulkRenameDialog
  open={dialogsStore.active === "bulk_rename"}
  onClose={() => dialogsStore.close()}
/>
<IndexHealthDialog
  open={dialogsStore.active === "index_health"}
  onClose={() => dialogsStore.close()}
/>
<PermissionHealthDialog
  open={dialogsStore.active === "permission_health"}
  onClose={() => dialogsStore.close()}
/>
<AnnotationDialogs />
<ResultContextMenu />
<HitViewer />
{#if quickLookStore.open}
  <QuickLook />
{/if}
<HoverPeek />
<ToastHost />
<!-- The kit's one tooltip layer: every cap says its name (and its shortcut) on hover and on
     keyboard focus (Oscillate's MASTER §2; Build 5.9, TASK-028). -->
<TooltipLayer />

<style>
  .app {
    display: flex;
    flex-direction: column;
    width: 100%;
    /* the window below the title bar the app draws (`Root.svelte`) */
    height: 100%;
    background: var(--bg-canvas);
    color: var(--text-primary);
  }
</style>
