import type { DesignerDraft } from "~/services/api/contracts";

export type ConflictDecision = "use_remote" | "use_local" | "fork";

export function resolveDesignerConflict(
  localDraft: DesignerDraft,
  remoteDraft: DesignerDraft
): ConflictDecision {
  if (localDraft.rules === remoteDraft.rules) {
    return "use_remote";
  }

  if (localDraft.name === remoteDraft.name && localDraft.sport === remoteDraft.sport) {
    return "use_local";
  }

  return "fork";
}
