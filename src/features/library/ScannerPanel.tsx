import { useState } from 'react'
import { DuplicateResults } from '../duplicates/DuplicateResults'
import { ScanDetails } from './ScanDetails'
import { errorMessage, useScanner } from './useScanner'
import type { ScanPhase } from './scannerApi'

const messages: Record<ScanPhase, string> = {
  running: 'Escaneando…',
  cancelling: 'Cancelando…',
  completed: 'Escaneo completado.',
  cancelled: 'Escaneo cancelado. Se muestran resultados parciales.',
  failed: 'El escaneo se interrumpió.',
}

export function ScannerPanel() {
  const [recursive, setRecursive] = useState(true)
  const { snapshot, selecting, cancelRequested, actionError, pollFailed, select, cancel, updateSnapshot } = useScanner()
  const phase = snapshot?.phase
  const active = phase === 'running' || phase === 'cancelling'
  const cancelling = phase === 'cancelling' || (active && cancelRequested)
  const busy = selecting || active
  const total = snapshot?.report.analysisTotal ?? 0
  const processed = snapshot?.report.analysisProcessed ?? 0
  const completed = phase === 'completed'

  return (
    <section className="scan-panel grid gap-4" aria-labelledby="scanner-title">
      <h2 id="scanner-title">Escanear carpeta</h2>
      <div className="scan-controls">
        <button type="button" className="scan-button primary" aria-disabled={busy} onClick={() => { void select(recursive) }}>
          Seleccionar carpeta
        </button>
        <label className="scan-option">
          <input type="checkbox" checked={recursive} disabled={busy} onChange={event => setRecursive(event.target.checked)} />
          Incluir subcarpetas
        </label>
        {active && <button type="button" className="scan-button" aria-disabled={cancelling} onClick={() => { void cancel() }}>
          Cancelar escaneo
        </button>}
      </div>
      <p className="description">El escaneo es de solo lectura. Los duplicados exactos y las posibles coincidencias por etiquetas se muestran por separado.</p>
      <p role="status" className="scan-status">
        {selecting ? 'Esperando la selección de carpeta…' : cancelling ? messages.cancelling : phase ? messages[phase] : ''}
      </p>
      {actionError && <p role="alert" className="scan-error">{actionError}</p>}
      {pollFailed && <p role="alert" className="scan-error">No se pudo actualizar el progreso. Reintentando…</p>}
      {snapshot && <div className="grid gap-4">
        <p className="scan-path"><strong>Carpeta:</strong> <bdi>{snapshot.root}</bdi><br />
          <span className="description">{snapshot.recursive ? 'Con subcarpetas' : 'Solo la carpeta seleccionada'}</span>
        </p>
        {(active || completed) && <progress className="scan-progress"
          aria-label={active && total > 0 ? 'Progreso del análisis de archivos' : 'Progreso del escaneo'}
          max={completed ? 1 : total || 1}
          value={completed ? 1 : total > 0 ? processed : undefined} />}
        {active && <p>{snapshot.report.analysisTotal === null ? 'Buscando archivos…'
          : processed < total ? `Analizando archivos: ${processed} de ${total}.`
            : 'Preparando resultados…'}</p>}
        {snapshot.error && <p role="alert" className="scan-error">{errorMessage(snapshot.error)}</p>}
        {phase === 'completed' && snapshot.report.candidates === 0 && <p>No se encontraron candidatos por extensión.</p>}
        <ScanDetails report={snapshot.report} active={active} scanId={snapshot.id} />
        {!active && snapshot.report.duplicates &&
          <DuplicateResults key={snapshot.id} root={snapshot.root} report={snapshot.report.duplicates} scanId={snapshot.id}
            onTrash={phase === 'completed' && snapshot.trashAvailable ? updateSnapshot : undefined} />}
      </div>}
      {!snapshot && !selecting && <p className="description">Sin biblioteca seleccionada.</p>}
    </section>
  )
}
