import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { DuplicateResults } from './DuplicateResults'
import type { DuplicateReport, MatchFile } from './types'

vi.mock('@tauri-apps/api/core', async importOriginal => ({
  ...await importOriginal<typeof import('@tauri-apps/api/core')>(),
  invoke: vi.fn(),
}))

afterEach(() => {
  cleanup()
  vi.mocked(invoke).mockReset()
})

function match(id: number, path: string, title: string | null = null): MatchFile {
  return {
    id, path, copyable: true, sizeBytes: '3', hardlinked: false,
    metadata: { title, artist: null, durationMs: null, bitrateKbps: null, sampleRateHz: null, channels: null },
  }
}

const report: DuplicateReport = {
  separator: '/', rootCopyable: true, indexed: 6, analyzed: 6, omitted: 1, aliases: 1, hashed: 5, recoverableBytes: '3',
  exact: [{ files: [match(1, 'a.wav'), match(2, 'set/b.wav')], recoverableBytes: '3' }],
  possible: [{ files: [match(1, 'a.wav', 'Café'), match(3, 'c.wav', 'CAFÉ')] }],
}

function sections() {
  return {
    exact: within(screen.getByRole('region', { name: 'Duplicados exactos' })),
    possible: within(screen.getByRole('region', { name: 'Posibles coincidencias por metadatos' })),
  }
}

describe('Resultados de coincidencias', () => {
  it('abre carpetas de ambas tablas solo con los identificadores del archivo y el escaneo', async () => {
    vi.mocked(invoke).mockResolvedValueOnce(undefined).mockRejectedValueOnce('changedFile')
    render(<DuplicateResults root="/fixture" report={report} scanId={7} />)
    const { exact, possible } = sections()
    const button = exact.getByRole('button', { name: 'Abrir carpeta de: /fixture/set/b.wav' })
    expect(button.querySelector('[data-icon="search"]')).not.toBeNull()
    fireEvent.click(button)
    expect(invoke).toHaveBeenNthCalledWith(1, 'file_open_location', { scanId: 7, fileId: 2 })
    fireEvent.click(possible.getByRole('button', { name: 'Abrir carpeta de: /fixture/c.wav' }))
    expect(invoke).toHaveBeenNthCalledWith(2, 'file_open_location', { scanId: 7, fileId: 3 })
    expect((await possible.findByRole('alert')).textContent).toContain('Vuelve a escanear')
  })

  it('separa tablas, no preselecciona y solo estima ahorro en exactos', () => {
    render(<DuplicateResults root="/fixture" report={report} />)
    const { exact, possible } = sections()

    expect(exact.getByText('/fixture/set/b.wav')).toBeDefined()
    expect(possible.getByText('/fixture/c.wav')).toBeDefined()
    expect(possible.queryByText('/fixture/set/b.wav')).toBeNull()
    expect(exact.getByText(/Ahorro estimado: 3 bytes/)).toBeDefined()
    expect(possible.queryByText(/Ahorro estimado:/)).toBeNull()
    expect(exact.getAllByRole<HTMLInputElement>('checkbox').every(input => !input.checked)).toBe(true)
    const row = exact.getByText('/fixture/a.wav').closest('tr')
    expect(row?.querySelector('br')).toBeNull()
    expect(row?.querySelector('.match-actions')).not.toBeNull()
    expect(screen.getByText(/1 omitidas/)).toBeDefined()
  })

  it('filtra por etiquetas normalizadas y mantiene la selección de cada tabla independiente', () => {
    render(<DuplicateResults root="/fixture" report={report} />)
    const { exact, possible } = sections()
    fireEvent.click(exact.getByRole('checkbox', { name: 'Seleccionar /fixture/a.wav' }))
    expect(possible.getByRole<HTMLInputElement>('checkbox', { name: 'Seleccionar /fixture/a.wav' }).checked).toBe(false)

    fireEvent.change(possible.getByRole('searchbox'), { target: { value: 'Cafe\u0301' } })
    expect(possible.getAllByRole('checkbox')).toHaveLength(2)
    fireEvent.change(possible.getByRole('searchbox'), { target: { value: 'archivo inexistente' } })
    expect(possible.getByText('Ningún archivo coincide con el filtro.')).toBeDefined()
    expect(exact.getAllByRole('checkbox')).toHaveLength(2)
  })

  it('ordena grupos, pagina filas y copia solo cuando se solicita', async () => {
    const writeText = vi.fn<(text: string) => Promise<void>>().mockResolvedValue(undefined)
    const clipboard = navigator.clipboard
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText } })
    try {
      const many = Array.from({ length: 27 }, (_, index) => match(index + 30, `track-${index}.wav`))
      render(<DuplicateResults root="/fixture/" report={{
        ...report, exact: [...report.exact, { files: many, recoverableBytes: '3' }],
      }} />)
      const { exact } = sections()
      expect(exact.getAllByRole('checkbox')).toHaveLength(25)
      fireEvent.change(exact.getByRole('combobox'), { target: { value: 'groupSize' } })
      expect(exact.getAllByRole('checkbox')[0]?.getAttribute('aria-label')).toBe('Seleccionar /fixture/track-0.wav')
      expect(writeText).not.toHaveBeenCalled()
      const copy = exact.getByRole('button', { name: 'Copiar ruta: /fixture/track-0.wav' })
      expect(copy.getAttribute('data-tooltip')).toBe('Copiar')
      expect(copy.querySelector('[data-icon="copy"]')).not.toBeNull()
      fireEvent.click(copy)
      await waitFor(() => expect(writeText).toHaveBeenCalledExactlyOnceWith('/fixture/track-0.wav'))
      const pagination = within(exact.getByRole('navigation', { name: 'Páginas: Duplicados exactos' }))
      expect(pagination.getByRole('status').textContent).toBe('Página 1 de 2')
      fireEvent.click(pagination.getByRole('button', { name: 'Siguiente' }))
      expect(pagination.getByRole('status').textContent).toBe('Página 2 de 2')
      expect(exact.getAllByRole('checkbox')).toHaveLength(4)
    } finally {
      Object.defineProperty(navigator, 'clipboard', { configurable: true, value: clipboard })
    }
  })
})
