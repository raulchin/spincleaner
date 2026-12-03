import { createContext } from 'react'
import type { TrackId } from './playbackApi'

export interface TrackControls {
  scanId: number | undefined
  fileId: number | undefined
  action: 'pause' | 'play' | null
  pending: boolean
  activate: (track: TrackId) => void
}

export const TrackContext = createContext<TrackControls | null>(null)
