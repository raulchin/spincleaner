import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { ReactNode } from 'react'
import { PlaybackBar } from './PlaybackBar'
import { controlPlayback, idle, loadPlayback, playbackMessage, watchPlayback } from './playbackApi'
import type { Control, TrackId } from './playbackApi'
import { TrackContext } from './trackContext'
import type { TrackControls } from './trackContext'

type VolumeChange = { id: number; value: number }
const applyVolume = ({ id, value }: VolumeChange) => controlPlayback(id, { action: 'volume', value })

export function PlaybackProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState(idle)
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState(false)
  const locked = useRef(false)
  const nextTrack = useRef<TrackId | null>(null)
  const nextVolume = useRef<VolumeChange | null>(null)
  const [volumeDraft, setVolumeDraft] = useState<VolumeChange | null>(null)

  useEffect(() => {
    let closed = false
    queueMicrotask(() => {
      if (closed) return
      void watchPlayback(status => { if (!closed) setState(status) })
        .catch((reason: unknown) => { if (!closed) setError(playbackMessage(reason)) })
    })
    return () => { closed = true }
  }, [])

  const submit = useCallback((task: () => Promise<unknown>) => {
    if (locked.current) return
    locked.current = true
    setPending(true)
    setError(null)
    void (async () => {
      let current: (() => Promise<unknown>) | null = task
      while (current) {
        setError(null)
        try { await current() }
        catch (reason) { setError(playbackMessage(reason)) }
        const track = nextTrack.current
        const volume = nextVolume.current
        nextTrack.current = null
        nextVolume.current = null
        current = track ? () => loadPlayback(track) : volume ? () => applyVolume(volume) : null
        if (track || !volume) setVolumeDraft(null)
      }
      locked.current = false
      setPending(false)
    })()
  }, [])

  const load = useCallback((track: TrackId) => {
    if (locked.current) { nextTrack.current = track }
    else { submit(() => loadPlayback(track)) }
  }, [submit])
  const control = (action: Control) => {
    const id = state.sessionId
    if (id === null) return
    if (action.action !== 'volume') {
      submit(() => controlPlayback(id, action))
      return
    }
    const volume = { id, value: action.value }
    setVolumeDraft(volume)
    if (locked.current) nextVolume.current = volume
    else submit(() => applyVolume(volume))
  }

  const scanId = state.track?.scanId
  const fileId = state.track?.fileId
  const sessionId = state.sessionId
  const trackAction = state.phase === 'playing' ? 'pause' : state.phase === 'paused' ? 'play' : null
  const trackControls = useMemo<TrackControls>(() => ({
    scanId, fileId, action: trackAction, pending,
    activate(track: TrackId) {
      if (sessionId !== null && trackAction !== null && track.scanId === scanId && track.fileId === fileId) {
        submit(() => controlPlayback(sessionId, { action: trackAction }))
      } else {
        load(track)
      }
    },
  }), [scanId, fileId, sessionId, trackAction, pending, submit, load])

  return <TrackContext value={trackControls}>
    {children}
    <PlaybackBar state={state} error={error} pending={pending} control={control}
      volumeDraft={volumeDraft?.id === state.sessionId ? volumeDraft.value : undefined} />
  </TrackContext>
}
