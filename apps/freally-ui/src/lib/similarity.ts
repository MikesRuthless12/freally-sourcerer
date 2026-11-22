// Build 7 (TASK-040): the Similarity lens ("You might mean"), the names near the one word searched.

interface SimilaritySettings {
  lens_similarity: { enabled: boolean; result_cap: number };
  lens_visibility: { similarity?: boolean };
  default_lens_result_limits: { similarity: number };
}

/** How many names the Similarity lens asks the indexer for: none while it is switched off
 *  (Options › Lenses › Similarity) or hidden (View › Lenses › Similarity), so its work is not done
 *  for a section no one sees; otherwise the smaller of its two caps. */
export function similarityLimit(s: SimilaritySettings): number {
  if (!s.lens_similarity.enabled || s.lens_visibility.similarity === false) return 0;
  return Math.min(s.default_lens_result_limits.similarity, s.lens_similarity.result_cap);
}
