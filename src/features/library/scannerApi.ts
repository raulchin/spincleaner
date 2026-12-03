import { invoke } from '@tauri-apps/api/core'
import type { DuplicateReport } from '../duplicates/types'

export type ScanPhase = 'running' | 'cancelling' | 'completed' | 'cancelled' | 'failed'
export type ScanError = 'busy' | 'unknownSession' | 'invalidFolder' | 'folderUnreadable' | 'internal'
export type ScanWarningKind = 'permissionDenied' | 'changed' | 'depthLimit' | 'io' | 'metadataUnavailable'

export interface ScanReport {
  filesSeen: number
  candidates: number
  symlinksSkipped: number
  hardlinkEntries: number
  bytesWithoutHardlinks: string | null
  warningCount: number
  files: { path: string; sizeBytes: string; trackId: number | null }[]
  warnings: { path: string; kind: ScanWarningKind }[]
  analysisTotal: number | null
  analysisProcessed: number
  duplicates: DuplicateReport | null
}

export interface ScanSnapshot {
  id: number
  root: string
  recursive: boolean
  phase: ScanPhase
  report: ScanReport
  error: ScanError | null
  trashAvailable: boolean
}

export const startScan = (recursive: boolean) =>
  invoke<ScanSnapshot | null>('scan_start', { recursive })

export const scanStatus = (id: number) => invoke<ScanSnapshot>('scan_status', { id })

export const cancelScan = (id: number) => invoke<ScanSnapshot>('scan_cancel', { id })
