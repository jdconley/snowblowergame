export function serializeCheckpoint(input: unknown): string {
  return JSON.stringify(input);
}

export function deserializeCheckpoint<T>(input: string): T {
  return JSON.parse(input) as T;
}
