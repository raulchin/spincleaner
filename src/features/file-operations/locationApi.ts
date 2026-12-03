import { invoke } from '@tauri-apps/api/core'

export const openFileLocation = (scanId: number, fileId: number) =>
  invoke<void>('file_open_location', { scanId, fileId })

export function locationMessage(error: unknown) {
  switch (error) {
    case 'unsupportedPlatform': return 'Abrir la carpeta del archivo solo está disponible en Linux.'
    case 'busy': return 'Hay otra operación en curso. Inténtalo de nuevo.'
    case 'staleSession':
    case 'unknownTrack': return 'La pista ya no está disponible. Vuelve a escanear la carpeta.'
    case 'changedFile': return 'El archivo o su carpeta cambiaron. Vuelve a escanear la carpeta.'
    default: return 'No se pudo abrir la ubicación en el gestor de archivos.'
  }
}
