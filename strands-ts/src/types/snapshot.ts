/**
 * Shared snapshot types for agent and multi-agent snapshots.
 */

import type { JSONValue } from './json.js'

/**
 * Current schema version of the snapshot format.
 */
export const SNAPSHOT_SCHEMA_VERSION = '1.0'

/**
 * Scope defines the context for snapshot data.
 */
export type Scope = 'agent' | 'multiAgent'

/**
 * Point-in-time capture of agent or orchestrator state.
 */
export interface Snapshot {
  /** Scope identifying the snapshot context (agent or multi-agent). */
  scope: Scope
  /** Schema version string for forward compatibility. */
  schemaVersion: string
  /** ISO 8601 timestamp of when snapshot was created. */
  createdAt: string
  /** Framework-owned state data. */
  data: Record<string, JSONValue>
  /** Application-owned data. Strands does not read or modify this. */
  appData: Record<string, JSONValue>
}

/**
 * A snapshot as it comes off storage, before normalization. This SDK writes the camelCase envelope
 * and strands-py writes a snake_case one, so either spelling may be present.
 *
 * @internal
 */
export interface StoredSnapshot {
  /** Scope identifying the snapshot context (agent or multi-agent). */
  scope: Scope
  /** Schema version string, as this SDK and strands-rs write it. */
  schemaVersion?: string
  /** Schema version string, as strands-py writes it. */
  schema_version?: string
  /** ISO 8601 creation timestamp, as this SDK and strands-rs write it. */
  createdAt?: string
  /** ISO 8601 creation timestamp, as strands-py writes it. */
  created_at?: string
  /** Framework-owned state data. */
  data: Record<string, JSONValue>
  /** Application-owned data, as this SDK and strands-rs write it. */
  appData?: Record<string, JSONValue>
  /** Application-owned data, as strands-py writes it. */
  app_data?: Record<string, JSONValue>
}

/**
 * The agent-scope `data` keys strands-py spells differently, from its spelling to this SDK's.
 *
 * The multiAgent scope is left out: its `state` payload is a different shape in each SDK, so
 * reading the orchestrator id would only carry a snapshot past the id check into a payload
 * `loadSnapshot` cannot restore.
 */
const PYTHON_DATA_KEYS: Record<string, string> = {
  system_prompt: 'systemPrompt',
  model_state: 'modelState',
  interrupt_state: 'interrupts',
}

/**
 * Reads a snapshot written by any Strands SDK into this SDK's keys.
 *
 * strands-py writes a snake_case envelope and spells some `data` keys differently, so a session
 * directory it wrote would otherwise fail to load here
 * ({@link https://github.com/strands-agents/harness-sdk/issues/6804 | #6804}).
 *
 * Keys are only ever added, never removed, so a snapshot from a future schema version keeps
 * whatever this version does not recognize — on the envelope and in `data` alike.
 *
 * @param stored - A snapshot parsed from storage
 * @returns The snapshot under this SDK's keys, with Python's spellings left beside the added ones
 * @internal
 */
export function normalizeSnapshot(stored: StoredSnapshot): Snapshot {
  const data = { ...stored.data }
  for (const [pythonKey, key] of Object.entries(PYTHON_DATA_KEYS)) {
    // A null carries over: loadSnapshot reads a present null systemPrompt as "clear it".
    const value = data[pythonKey]
    if (value !== undefined && !(key in data)) {
      data[key] = value
    }
  }

  // A snapshot carrying neither spelling stays unversioned, so loadSnapshot reports it as it does
  // any version it does not support.
  return {
    ...stored,
    schemaVersion: stored.schemaVersion ?? stored.schema_version,
    createdAt: stored.createdAt ?? stored.created_at,
    data,
    appData: stored.appData ?? stored.app_data ?? {},
  } as Snapshot
}
