import { cleanup, render, screen, within } from '@testing-library/react'
import { afterEach, describe, expect, it } from 'vitest'
import { App } from './App'

afterEach(cleanup)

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

  it('muestra el selector en la biblioteca sin fingir actividad', () => {
    render(<App />)

    const panel = screen.getByRole('region', { name: 'Escanear carpeta' })
    expect(within(panel).getByText('Sin biblioteca seleccionada.')).toBeDefined()
    expect(within(panel).getByRole('button', { name: 'Seleccionar carpeta' })).toBeDefined()
    expect(within(panel).queryByRole('button', { name: 'Cancelar escaneo' })).toBeNull()
    expect(screen.queryByRole('progressbar')).toBeNull()
  })
})
