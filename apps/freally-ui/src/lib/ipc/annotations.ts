// Build 8 (TASK-044 to TASK-046): tags, notes and collections, kept by the
// indexer beside its index, never in the files. The app only asks.

import { call } from "./client";

export interface FileAnnotations {
  path: string;
  tags: string[];
  note: string;
  /** The collections the file is in, by name. */
  collections: string[];
}

export interface TagCount {
  tag: string;
  count: number;
}

export interface CollectionCount {
  name: string;
  count: number;
}

export interface AnnotationsListing {
  files: FileAnnotations[];
  tags: TagCount[];
  collections: CollectionCount[];
}

/** What each of `paths` carries, and every tag and collection in use. */
export function get(paths: string[]): Promise<AnnotationsListing> {
  return call<AnnotationsListing>("annotations_get", { paths });
}

export function editTags(paths: string[], add: string[], remove: string[]): Promise<void> {
  return call<void>("annotations_tags", { paths, add, remove });
}

export function setNote(path: string, note: string): Promise<void> {
  return call<void>("annotations_note", { path, note });
}

export function collectionAdd(name: string, paths: string[]): Promise<void> {
  return call<void>("collections_add", { name, paths });
}

export function collectionRemove(name: string, paths: string[]): Promise<void> {
  return call<void>("collections_remove", { name, paths });
}

export function collectionRename(from: string, to: string): Promise<void> {
  return call<void>("collections_rename", { from, to });
}

export function collectionDelete(name: string): Promise<void> {
  return call<void>("collections_delete", { name });
}
