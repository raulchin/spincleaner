import { useEffect, useRef, useState } from 'react'
import { cancelScan, scanStatus, startScan } from './scannerApi'
import type { ScanSnapshot } from './scannerApi'

const POLL_INTERVAL_MS = 250
const canPoll = (snapshot: ScanSnapshot | null) =>
  snapshot?.phase === 'running' || snapshot?.phase === 'cancelling'

export function useScanner() {
  const [snapshot, setSnapshot] = useState<ScanSnapshot | null>(null)
  const [selecting, setSelecting] = useState(false)
  const [cancelRequested, setCancelRequested] = useState(false)
  const [actionError, setActionError] = useState<string | null>(null)
  const [pollFailed, setPollFailed] = useState(false)
  const activeId = snapshot && canPoll(snapshot) ? snapshot.id : null
  const commandPending = useRef(false)

  useEffect(() => {
    if (activeId === null) return
    const id = activeId

    let disposed = false
    let timer: number
    const schedule = () => { timer = window.setTimeout(() => void refresh(), POLL_INTERVAL_MS) }
    async function refresh() {
      try {
        const current = await scanStatus(id)
        if (disposed) return
        setSnapshot(current)
        setPollFailed(false)
        if (canPoll(current)) schedule()
      } catch {
        if (disposed) return
        setPollFailed(true)
        schedule()
      }
    }
    schedule()
    return () => {
      disposed = true
      window.clearTimeout(timer)
    }
  }, [activeId])

  async function select(recursive: boolean) {
    if (commandPending.current || activeId !== null) return
    commandPending.current = true
    setSelecting(true)
    setActionError(null)
    try {
      const session = await startScan(recursive)
      if (session) {
        setSnapshot(session)
        setCancelRequested(false)
        setPollFailed(false)
      }
    } catch (reason) {
      setActionError(errorMessage(reason))
    } finally {
      setSelecting(false)
      commandPending.current = false
    }
  }

  async function cancel() {
    if (commandPending.current || activeId === null || snapshot?.phase !== 'running' || cancelRequested) return
    commandPending.current = true
    setCancelRequested(true)
    setActionError(null)
    try {
      // El estado autoritativo llega por una única vía, incluso si finalizó al cancelar.
      await cancelScan(activeId)
    } catch (reason) {
      setCancelRequested(false)
      setActionError(errorMessage(reason))
    } finally {
      commandPending.current = false
    }
  }

  function updateSnapshot(updated: ScanSnapshot) {
    setSnapshot(previous => previous?.id === updated.id ? updated : previous)
  }

  return { snapshot, selecting, cancelRequested, actionError, pollFailed, select, cancel, updateSnapshot }
}

export function errorMessage(reason: unknown) {
  switch (reason) {
    case 'busy': return 'Ya hay un selector o un escaneo en curso.'
    case 'unknownSession': return 'La sesión de escaneo ya no está disponible.'
    case 'invalidFolder': return 'Selecciona una carpeta local sin enlaces simbólicos en su ruta.'
    case 'folderUnreadable': return 'No se pudo leer la carpeta seleccionada.'
    case 'internal': return 'No se pudo continuar el escaneo.'
    default: return 'No se pudo comunicar con SpinCleaner. Usa la aplicación de escritorio.'
  }
}
