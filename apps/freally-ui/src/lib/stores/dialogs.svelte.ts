// Modal dialog store — single-active-modal pattern. Phase 11 surfaces three
// modals (about / organize-bookmarks / settings-placeholder); the wizard
// has its own gate via settings.first_run_complete.

export type ModalId =
  | null
  | "about"
  | "organize_bookmarks"
  | "organize_macros"
  | "snapshots"
  | "monitors"
  | "new_bookmark"
  | "settings"
  | "connect_endpoint"
  | "custom_extractor_manager"
  | "index_health"
  | "permission_health"
  | "bulk_rename";

class DialogsStore {
  active = $state<ModalId>(null);

  open(id: Exclude<ModalId, null>) {
    this.active = id;
  }
  close() {
    this.active = null;
  }
}

export const dialogsStore = new DialogsStore();
