import { useContext } from 'react'
import { TrackContext } from './trackContext'
import { PauseIcon, PlayIcon } from '../../components/ActionIcons'

export function TrackButton({ scanId, fileId, path }: { scanId?: number; fileId: number; path: string }) {
  const controls = useContext(TrackContext)
  if (scanId === undefined || controls === null) return null
  const active = controls.scanId === scanId && controls.fileId === fileId && controls.action !== null
  const playing = active && controls.action === 'pause'
  const label = playing ? 'Pausar' : 'Reproducir'
  const pending = active && controls.pending
  return <button className="scan-button icon-button" type="button" title={label}
    data-tooltip={label} aria-label={`${label}: ${path}`} aria-disabled={pending}
    onClick={() => { if (!pending) controls.activate({ scanId, fileId }) }}>
    {playing ? <PauseIcon /> : <PlayIcon />}
  </button>
}
