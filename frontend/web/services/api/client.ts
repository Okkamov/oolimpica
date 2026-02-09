export type ApiErrorInput = {
  status: number;
  payload?: Record<string, unknown>;
};

export function mapApiError(input: ApiErrorInput): string {
  void input;
  // TODO(F0->F1): map backend error contract to user-facing messages.
  return "Unknown API error";
}
