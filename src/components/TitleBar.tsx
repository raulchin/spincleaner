import { useState } from 'react'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { CloseIcon, MaximizeIcon, MinimizeIcon, SidebarIcon } from './ActionIcons'

type WindowAction = 'minimize' | 'toggleMaximize' | 'close'

export function TitleBar({ sidebarVisible, toggleSidebar }: {
  sidebarVisible: boolean
  toggleSidebar: () => void
}) {
  const [failed, setFailed] = useState(false)
  const sidebarAction = sidebarVisible ? 'Ocultar barra lateral' : 'Mostrar barra lateral'

  async function run(action: WindowAction) {
    setFailed(false)
    try { await getCurrentWindow()[action]() }
    catch { setFailed(true) }
  }

  return <div className="titlebar">
    <div className="titlebar-drag" data-tauri-drag-region>
      <span data-tauri-drag-region>SpinCleaner</span>
    </div>
    <div className="titlebar-controls">
      <button type="button" aria-controls="app-sidebar" aria-expanded={sidebarVisible}
        aria-label={sidebarAction} title={sidebarAction} onClick={toggleSidebar}>
        <SidebarIcon expanded={sidebarVisible} />
      </button>
      {isTauri() && <>
        <button type="button" aria-label="Minimizar" title="Minimizar"
          onClick={() => { void run('minimize') }}><MinimizeIcon /></button>
        <button type="button" aria-label="Maximizar o restaurar" title="Maximizar o restaurar"
          onClick={() => { void run('toggleMaximize') }}><MaximizeIcon /></button>
        <button className="titlebar-close" type="button" aria-label="Cerrar" title="Cerrar"
          onClick={() => { void run('close') }}><CloseIcon /></button>
      </>}
    </div>
    {failed && <p className="sr-only" role="alert">No se pudo controlar la ventana.</p>}
  </div>
}
