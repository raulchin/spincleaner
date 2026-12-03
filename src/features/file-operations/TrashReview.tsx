import { useEffect, useRef, useState } from 'react'
import type { RefObject } from 'react'
import type { ScanSnapshot } from '../library/scannerApi'
import { applyTrash, discardTrash, maxTrashItems, previewTrash, trashMessage } from './trashApi'
import type { TrashOutcome, TrashPreview } from './trashApi'

export function TrashReview({ scanId, selected, onUpdate, hasExactGroups = true }: {
  scanId: number; selected: number[]; onUpdate: (snapshot: ScanSnapshot) => void; hasExactGroups?: boolean
}) {
  const [preview, setPreview] = useState<TrashPreview | null>(null)
  const [outcomes, setOutcomes] = useState<TrashOutcome[]>([])
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const button = useRef<HTMLButtonElement>(null)

  async function review() {
    setBusy(true)
    setError(null)
    setOutcomes([])
    try { setPreview(await previewTrash(scanId, selected)) }
    catch (reason) { setError(trashMessage(reason)) }
    finally { setBusy(false) }
  }

  function close() {
    if (!preview || busy) return
    const { token } = preview
    setPreview(null)
    void discardTrash(scanId, token).catch((reason: unknown) => setError(trashMessage(reason)))
  }

  async function confirm(acknowledged: boolean) {
    if (!preview || busy || !acknowledged) return
    setBusy(true)
    try {
      const batch = await applyTrash(scanId, preview.token, acknowledged)
      onUpdate(batch.snapshot)
      setOutcomes(batch.outcomes)
    } catch (reason) {
      setError(trashMessage(reason))
    } finally {
      setPreview(null)
      setBusy(false)
    }
  }

  return <>
    {hasExactGroups && <div className="scan-controls">
      <button ref={button} className="scan-button" type="button" disabled={busy || selected.length === 0 || selected.length > maxTrashItems}
        onClick={() => { void review() }}>Revisar envío a la papelera</button>
      {selected.length > maxTrashItems && <p className="scan-error">Máximo {maxTrashItems} archivos por operación.</p>}
    </div>}
    {error && <p role="alert" className="scan-error">{error}</p>}
    {outcomes.length > 0 && <OutcomeList outcomes={outcomes} />}
    {preview && <Confirmation preview={preview} busy={busy} close={close} confirm={confirm} returnFocus={button} />}
  </>
}

function Confirmation({ preview, busy, close, confirm, returnFocus }: {
  preview: TrashPreview; busy: boolean; close: () => void; confirm: (acknowledged: boolean) => Promise<void>
  returnFocus: RefObject<HTMLButtonElement | null>
}) {
  const [acknowledged, setAcknowledged] = useState(false)
  const dialog = useRef<HTMLDialogElement>(null)
  const cancel = useRef<HTMLButtonElement>(null)
  useEffect(() => {
    const element = dialog.current
    const trigger = returnFocus.current
    if (!element) return
    element.showModal()
    cancel.current?.focus()
    return () => {
      element.close()
      trigger?.focus()
    }
  }, [returnFocus])

  return <dialog ref={dialog} className="trash-dialog" aria-labelledby="trash-title" aria-describedby="trash-warning"
    onCancel={event => { event.preventDefault(); close() }}>
    <div className="grid gap-4">
      <h2 id="trash-title">Enviar a la papelera: {preview.items.length} {preview.items.length === 1 ? 'archivo' : 'archivos'}</h2>
      <p>Se moverán solo estas rutas a la papelera del sistema. El reproductor se detendrá.</p>
      <ul className="trash-paths" aria-label="Rutas que se moverán">
        {preview.items.map(item => <li key={item.id}><bdi>{item.path}</bdi></li>)}
      </ul>
      <p id="trash-warning">Mover pistas puede romper referencias en Rekordbox u otras bibliotecas DJ, incluso fuera de sus carpetas habituales. SpinCleaner no modifica sus bases de datos.</p>
      <label className="scan-option">
        <input type="checkbox" checked={acknowledged} disabled={busy} onChange={event => setAcknowledged(event.target.checked)} />
        He revisado estas rutas y sus referencias en bibliotecas DJ.
      </label>
      <div className="scan-controls">
        <button ref={cancel} className="scan-button" type="button" disabled={busy} onClick={close}>Cancelar</button>
        <button className="scan-button trash-confirm" type="button" disabled={busy || !acknowledged}
          onClick={() => { void confirm(acknowledged) }}>Confirmar envío a la papelera</button>
      </div>
      {busy && <p role="status">Verificando los archivos y enviándolos a la papelera…</p>}
    </div>
  </dialog>
}

function OutcomeList({ outcomes }: { outcomes: TrashOutcome[] }) {
  const moved = outcomes.filter(outcome => outcome.moved).length
  return <section aria-label="Resultado de la papelera" className="grid gap-2">
    <p role="status">Enviados a la papelera: {moved} de {outcomes.length}.</p>
    <ul className="scan-paths">{outcomes.map(({ item, moved, error }) =>
      <li key={item.id}><bdi>{item.path}</bdi> — {moved ? 'En la papelera' : trashMessage(error)}</li>)}</ul>
    <p className="description">Para restaurar un archivo, usa la papelera de tu sistema. Si cambió una ruta o restauraste un archivo, vuelve a escanear para actualizar los grupos.</p>
  </section>
}
