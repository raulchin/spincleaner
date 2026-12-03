import { invoke } from '@tauri-apps/api/core'
import type { ScanSnapshot } from '../library/scannerApi'

export const maxTrashItems = 100

export interface TrashItem { id: number; path: string }
export interface TrashPreview { token: string; items: TrashItem[] }
export interface TrashOutcome { item: TrashItem; moved: boolean; error: string | null }
export interface TrashBatch { outcomes: TrashOutcome[]; snapshot: ScanSnapshot }

export const previewTrash = (scanId: number, fileIds: number[]) =>
  invoke<TrashPreview>('trash_preview', { scanId, fileIds })
export const applyTrash = (scanId: number, token: string, djAcknowledged: boolean) =>
  invoke<TrashBatch>('trash_apply', { scanId, token, djAcknowledged })
export const discardTrash = (scanId: number, token: string) =>
  invoke<void>('trash_discard', { scanId, token })

export function trashMessage(error: unknown): string {
  switch (error) {
    case 'unsupportedPlatform': return 'La papelera de SpinCleaner solo está disponible en Linux.'
    case 'busy': return 'Hay otro escaneo, selector u operación en curso.'
    case 'staleScan': return 'Vuelve a completar el escaneo antes de usar la papelera.'
    case 'invalidSelection': return 'Selecciona entre 1 y 100 archivos distintos.'
    case 'notExact': return 'Solo se admiten archivos de un grupo de duplicados exactos vigente.'
    case 'lastCopy': return 'Deja al menos una copia sin seleccionar en cada grupo.'
    case 'protectedPath': return 'La ruta está protegida por pertenecer a una papelera, biblioteca DJ o dispositivo de exportación.'
    case 'hardlinked': return 'No se envían a la papelera archivos con enlaces duros.'
    case 'unsafePath': return 'No se puede confirmar de forma fiable el texto de la ruta.'
    case 'invalidPreview': return 'La vista previa ya no es válida. Revísala y confirma de nuevo.'
    case 'audioBusy': return 'No se pudo detener el reproductor y liberar el audio.'
    case 'changedFile': return 'El archivo o su ruta cambió desde el escaneo.'
    case 'noVerifiedCopy': return 'No queda otra copia verificable; no se movió el archivo.'
    case 'contentMismatch': return 'Los bytes ya no coinciden con el grupo exacto verificado.'
    case 'readFailed': return 'No se pudo leer el archivo para verificarlo.'
    case 'trashUnavailable': return 'La papelera del sistema no aceptó el archivo.'
    case 'unconfirmed': return 'No se pudo confirmar el resultado. Comprueba la papelera y vuelve a escanear.'
    default: return 'No se pudo completar la operación. Comprueba la papelera y vuelve a escanear.'
  }
}
