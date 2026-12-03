import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { App } from './App'

const windowControls = vi.hoisted(() => ({
  isTauri: vi.fn(() => true),
  close: vi.fn(() => Promise.resolve()),
  minimize: vi.fn(() => Promise.resolve()),
  toggleMaximize: vi.fn(() => Promise.resolve()),
}))

vi.mock('@tauri-apps/api/core', async importOriginal => ({
  ...await importOriginal<typeof import('@tauri-apps/api/core')>(),
  isTauri: windowControls.isTauri,
}))

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => windowControls,
}))

afterEach(() => {
  cleanup()
  vi.clearAllMocks()
})

describe('Pantalla inicial', () => {
  it('presenta la marca y el título de la biblioteca en sus regiones', () => {
    render(<App />)

    const banner = screen.getByRole('banner')
    const workspace = screen.getByRole('main')
    expect(within(banner).getByText('SpinCleaner')).toBeDefined()
    expect(within(workspace).getByRole('heading', { level: 1, name: 'Biblioteca' })).toBeDefined()
  })

  it('ofrece un enlace de salto a una región principal enfocable', () => {
    render(<App />)

    const skip = screen.getByRole('link', { name: 'Saltar al contenido' })
    const workspace = screen.getByRole('main')
    expect(skip.getAttribute('href')).toBe(`#${workspace.id}`)
    workspace.focus()
    expect(document.activeElement).toBe(workspace)
  })

  it('oculta y restaura la barra lateral sin retirar el contenido principal', () => {
    render(<App />)

    const hide = screen.getByRole('button', { name: 'Ocultar barra lateral' })
    expect(hide.getAttribute('aria-expanded')).toBe('true')
    fireEvent.click(hide)
    expect(screen.queryByText('Biblioteca musical')).toBeNull()
    expect(document.querySelector('.app-shell')?.classList.contains('sidebar-hidden')).toBe(true)
    expect(screen.getByRole('main')).toBeDefined()
    const show = screen.getByRole('button', { name: 'Mostrar barra lateral' })
    expect(show.getAttribute('aria-expanded')).toBe('false')
    fireEvent.click(show)
    expect(screen.getByText('Biblioteca musical')).toBeDefined()
  })

  it('ofrece controles mínimos en la barra personalizada', () => {
    render(<App />)

    const minimize = screen.getByRole('button', { name: 'Minimizar' })
    const controls = within(minimize.parentElement!)
    fireEvent.click(minimize)
    fireEvent.click(controls.getByRole('button', { name: 'Maximizar o restaurar' }))
    fireEvent.click(controls.getByRole('button', { name: 'Cerrar' }))
    expect(controls.getByRole('button', { name: 'Ocultar barra lateral' })).toBeDefined()
    expect(windowControls.minimize).toHaveBeenCalledOnce()
    expect(windowControls.toggleMaximize).toHaveBeenCalledOnce()
    expect(windowControls.close).toHaveBeenCalledOnce()
  })

  it('mantiene el botón lateral en la vista web sin ofrecer controles nativos', () => {
    windowControls.isTauri.mockReturnValueOnce(false)
    render(<App />)

    expect(screen.getByRole('button', { name: 'Ocultar barra lateral' })).toBeDefined()
    expect(screen.queryByRole('button', { name: 'Minimizar' })).toBeNull()
  })

  it('muestra el selector en la biblioteca sin fingir actividad', () => {
    render(<App />)

    const panel = screen.getByRole('region', { name: 'Escanear carpeta' })
    expect(within(panel).getByText('Sin biblioteca seleccionada.')).toBeDefined()
    expect(within(panel).getByRole('button', { name: 'Seleccionar carpeta' })).toBeDefined()
    expect(within(panel).queryByRole('button', { name: 'Cancelar escaneo' })).toBeNull()
    expect(screen.queryByRole('progressbar')).toBeNull()
  })
})
