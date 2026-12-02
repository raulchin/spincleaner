export interface AudioMetadata {
  title: string | null
  artist: string | null
  durationMs: number | null
  bitrateKbps: number | null
  sampleRateHz: number | null
  channels: number | null
}

export interface MatchFile {
  id: number
  path: string
  copyable: boolean
  sizeBytes: string
  hardlinked: boolean
  metadata: AudioMetadata
}

export interface MatchGroup {
  files: MatchFile[]
  recoverableBytes?: string | null
}

export interface DuplicateReport {
  separator: string
  rootCopyable: boolean
  indexed: number
  analyzed: number
  omitted: number
  aliases: number
  hashed: number
  exact: MatchGroup[]
  possible: MatchGroup[]
  recoverableBytes: string | null
}
