import { useState } from 'react'
import type { Control, PlaybackState } from './playbackApi'
import { playbackMessage } from './playbackApi'
import { PauseIcon, PlayIcon, StopIcon } from '../../components/ActionIcons'

const labels: Record<PlaybackState['phase'], string> = {
  idle: 'Sin pista seleccionada.',
  loading: 'Cargando audio…',
  playing: 'Reproduciendo',
  paused: 'En pausa',
  stopped: 'Detenido',
  ended: 'Fin de pista',
  failed: 'Reproducción interrumpida',
}

function time(ms: number | null) {
  if (ms === null) return '—'
  const seconds = Math.floor(ms / 1000)
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`
}

export function PlaybackBar({ state, pending, error, control, volumeDraft }: {
  state: PlaybackState; pending: boolean; error: string | null; control: (action: Control) => void
  volumeDraft: number | undefined
}) {
  const active = state.sessionId !== null
  const disabled = !active || pending || state.phase === 'loading'
  const playing = state.phase === 'playing'
  const playLabel = playing ? 'Pausar' : 'Reproducir'
  const resetPosition = state.phase === 'stopped' || state.phase === 'ended' || state.phase === 'failed'
  const message = error ?? (state.error ? playbackMessage(state.error) : null)
  const volume = volumeDraft ?? state.volume
  return <aside className="player-bar" aria-label="Reproductor">
    <div className="player-label">
      <h2>Reproductor</h2>
      {state.label && <bdi title={state.label}>{state.label}</bdi>}
      <p role="status" className="description">{labels[state.phase]}</p>
    </div>
    <div className="scan-controls">
      <button className="scan-button icon-button" type="button" disabled={disabled}
        title={playLabel} data-tooltip={playLabel} aria-label={playLabel}
        onClick={() => control({ action: playing ? 'pause' : 'play' })}>
        {playing ? <PauseIcon /> : <PlayIcon />}
      </button>
      <button className="scan-button icon-button" type="button" disabled={disabled || state.phase === 'stopped'}
        title="Detener" data-tooltip="Detener" aria-label="Detener"
        onClick={() => control({ action: 'stop' })}><StopIcon /></button>
    </div>
    <TrackPosition key={`${state.sessionId}:${resetPosition ? state.phase : 'active'}`}
      state={state} disabled={disabled} control={control} />
    <label className="player-volume">Volumen
      <input type="range" min={0} max={100} step={1} value={volume}
        disabled={!active || state.phase === 'loading' || (pending && volumeDraft === undefined)}
        aria-valuetext={volume === 0 ? 'Silencio' : undefined}
        onChange={event => control({ action: 'volume', value: event.currentTarget.valueAsNumber })} />
    </label>
    <div role="alert" className="scan-error player-error">{message && <p>{message}</p>}</div>
  </aside>
}

function TrackPosition({ state, disabled, control }: {
  state: PlaybackState; disabled: boolean; control: (action: Control) => void
}) {
  const [draft, setDraft] = useState<number | null>(null)
  const duration = state.durationMs
  const position = draft ?? state.positionMs
  const available = state.seekable && duration !== null
  const scale = Math.max(1, Math.ceil((duration ?? 0) / 100))

  return <div className="player-position">
    <label>Posición <span>{time(position)} / {time(duration)}</span>
      <input type="range" min={0} max={scale} step={1} value={Math.min(Math.round(position / 100), scale)}
        disabled={disabled || !available} aria-valuetext={`${time(position)} de ${time(duration)}`}
        onChange={event => setDraft(Math.min(Number(event.target.value) * 100, duration ?? 0))} />
    </label>
    {available && <button className="scan-button" type="button" disabled={disabled || draft === null}
      onClick={() => { if (draft !== null) { control({ action: 'seek', value: draft }); setDraft(null) } }}>Ir a posición</button>}
    {state.sessionId !== null && !available && state.phase !== 'loading' &&
      <p className="description">Búsqueda no disponible para esta pista.</p>}
  </div>
}
