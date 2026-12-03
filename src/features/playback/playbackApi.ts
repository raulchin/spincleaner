import { Channel, invoke, isTauri } from '@tauri-apps/api/core'

export interface TrackId { scanId: number; fileId: number }

type PlaybackPhase = 'idle' | 'loading' | 'playing' | 'paused' | 'stopped' | 'ended' | 'failed'

export interface PlaybackState {
  sessionId: number | null
  track: TrackId | null
  label: string | null
  phase: PlaybackPhase
  positionMs: number
  durationMs: number | null
  seekable: boolean
  volume: number
  error: string | null
}

export type Control =
  | { action: 'play' | 'pause' | 'stop' }
  | { action: 'seek' | 'volume'; value: number }

export const idle: PlaybackState = {
  sessionId: null, track: null, label: null, phase: 'idle',
  positionMs: 0, durationMs: null, seekable: false, volume: 50, error: null,
}

export async function watchPlayback(listener: (state: PlaybackState) => void) {
  if (!isTauri()) return
  await invoke('playback_watch', { events: new Channel(listener) })
}

export const loadPlayback = (track: TrackId) => invoke('playback_load', { track })
export const controlPlayback = (id: number, control: Control) =>
  invoke('playback_control', { id, control })

export function playbackMessage(reason: unknown) {
  switch (reason) {
    case 'unknownTrack': return 'La pista no está disponible en este escaneo.'
    case 'staleSession': return 'La sesión ya no está activa. Vuelve a elegir una pista.'
    case 'changedFile': return 'El archivo o su carpeta cambió. Vuelve a escanear antes de reproducir.'
    case 'readFailed': return 'No se pudo leer el audio.'
    case 'unsupportedFormat': return 'El formato o códec de este archivo no es compatible con el reproductor.'
    case 'decodeFailed': return 'No se pudo decodificar el audio.'
    case 'outputUnavailable': return 'No se pudo usar la salida de audio predeterminada.'
    case 'seekUnavailable': return 'No se pudo buscar en esta pista; puedes reproducirla desde el inicio.'
    case 'busy': return 'El reproductor está ocupado. Vuelve a intentarlo.'
    case 'invalidControl': return 'El valor del control está fuera de rango.'
    default: return 'No se pudo comunicar con el reproductor de escritorio.'
  }
}
