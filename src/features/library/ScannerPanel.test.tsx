import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ScannerPanel } from './ScannerPanel'
import { cancelScan, scanStatus, startScan } from './scannerApi'
import type { ScanReport, ScanSnapshot } from './scannerApi'

vi.mock('./scannerApi', () => ({
  cancelScan: vi.fn(),
  scanStatus: vi.fn(),
  startScan: vi.fn(),
}))

const report: ScanReport = {
  filesSeen: 4, candidates: 2, symlinksSkipped: 1, hardlinkEntries: 0,
  bytesWithoutHardlinks: '5', warningCount: 1,
  files: [{ path: 'demo.MP3', sizeBytes: '5', trackId: null }],
  warnings: [{ path: 'privada', kind: 'permissionDenied' }],
  analysisTotal: null, analysisProcessed: 0, duplicates: null,
}
const running: ScanSnapshot = {
  id: 42, root: '/tmp/scanner-fixture', recursive: false, phase: 'running', trashAvailable: true,
  error: null, report: { ...report, filesSeen: 0, candidates: 0, bytesWithoutHardlinks: '0', warningCount: 0, files: [], warnings: [] },
}

beforeEach(() => {
  vi.resetAllMocks()
  vi.useFakeTimers()
})
afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

const select = async () => {
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Seleccionar carpeta' }))
  })
}
const tick = (ms: number) => act(async () => { await vi.advanceTimersByTimeAsync(ms) })
const count = (label: string) => screen.getByText(label).nextElementSibling?.textContent

describe('Escáner', () => {
  it('respeta la opción de subcarpetas y no inicia progreso si se cierra el selector', async () => {
    vi.mocked(startScan).mockResolvedValueOnce(null)
    render(<ScannerPanel />)

    fireEvent.click(screen.getByRole('checkbox', { name: 'Incluir subcarpetas' }))
    await select()
    await tick(1_000)

    expect(startScan).toHaveBeenCalledExactlyOnceWith(false)
    expect(scanStatus).not.toHaveBeenCalled()
    expect(screen.queryByRole('progressbar')).toBeNull()
    expect(screen.getByText('Sin biblioteca seleccionada.')).toBeDefined()
  })

  it('muestra progreso real y conserva el resultado parcial al cancelar', async () => {
    const partial = { ...running, report }
    vi.mocked(startScan).mockResolvedValueOnce(running)
    vi.mocked(scanStatus)
      .mockResolvedValueOnce(partial)
      .mockResolvedValueOnce({ ...partial, phase: 'cancelled' })
    vi.mocked(cancelScan).mockResolvedValueOnce({ ...partial, phase: 'cancelling' })
    render(<ScannerPanel />)
    await select()
    await select()
    expect(startScan).toHaveBeenCalledTimes(1)
    expect(screen.getByRole('progressbar').hasAttribute('value')).toBe(false)

    await tick(250)
    expect(count('Archivos revisados')).toBe('4')
    const cancel = screen.getByRole('button', { name: 'Cancelar escaneo' })
    await act(async () => { fireEvent.click(cancel); fireEvent.click(cancel) })
    expect(cancelScan).toHaveBeenCalledExactlyOnceWith(42)
    expect(screen.getByRole('status').textContent).toBe('Cancelando…')

    await tick(250)
    expect(screen.getByRole('status').textContent).toContain('resultados parciales')
    expect(screen.queryByRole('progressbar')).toBeNull()
    expect(count('Candidatos por extensión')).toBe('2')
    const lists = screen.getAllByRole('list', { hidden: true })
    expect(within(lists[0]!).getByText('demo.MP3')).toBeDefined()
    expect(within(lists[1]!).getByText('privada')).toBeDefined()
    await tick(1_000)
    expect(scanStatus).toHaveBeenCalledTimes(2)
  })

  it('distingue la búsqueda, el avance medido y la finalización', async () => {
    const analyzed = (analysisProcessed: number) => ({
      ...running, report: { ...report, analysisTotal: 10, analysisProcessed },
    })
    vi.mocked(startScan).mockResolvedValueOnce(running)
    vi.mocked(scanStatus)
      .mockResolvedValueOnce(analyzed(0))
      .mockResolvedValueOnce(analyzed(7))
      .mockResolvedValueOnce(analyzed(10))
      .mockResolvedValueOnce({ ...analyzed(10), phase: 'completed' })
    render(<ScannerPanel />)

    await select()
    const progress = () => screen.getByRole<HTMLProgressElement>('progressbar')
    expect(progress().hasAttribute('value')).toBe(false)
    expect(screen.getByText('Buscando archivos…')).toBeDefined()
    await tick(250)
    expect(progress().getAttribute('value')).toBe('0')
    await tick(250)
    expect(progress().value).toBe(7)
    expect(progress().max).toBe(10)
    expect(screen.getByText('Analizando archivos: 7 de 10.')).toBeDefined()
    await tick(250)
    expect(screen.getByText('Preparando resultados…')).toBeDefined()
    await tick(250)
    expect(progress().value).toBe(progress().max)
    expect(screen.getByRole('status').textContent).toBe('Escaneo completado.')
  })

  it('no muestra una barra completa si se interrumpe el escaneo sin candidatos', async () => {
    vi.mocked(startScan).mockResolvedValueOnce(running)
    const empty = { ...running, report: { ...running.report, analysisTotal: 0 } }
    vi.mocked(scanStatus).mockResolvedValueOnce(empty)
      .mockResolvedValueOnce({ ...empty, phase: 'failed', error: 'internal' })
    render(<ScannerPanel />)
    await select()
    await tick(250)
    expect(screen.getByRole('progressbar').hasAttribute('value')).toBe(false)
    expect(screen.getByText('Preparando resultados…')).toBeDefined()
    await tick(250)
    expect(screen.queryByRole('progressbar')).toBeNull()
    expect(screen.getByRole('status').textContent).toBe('El escaneo se interrumpió.')
  })

  it('muestra un error al seleccionar y se recupera al reintentar', async () => {
    vi.mocked(startScan).mockRejectedValueOnce('folderUnreadable').mockResolvedValueOnce(running)
    vi.mocked(scanStatus).mockResolvedValueOnce({ ...running, phase: 'completed' })
    render(<ScannerPanel />)

    await select()
    expect(screen.getByRole('alert').textContent).toBe('No se pudo leer la carpeta seleccionada.')
    await select()
    await tick(250)
    expect(screen.queryByRole('alert')).toBeNull()
    expect(screen.getByText('No se encontraron candidatos por extensión.')).toBeDefined()
  })

  it('reintenta si falla una consulta de progreso', async () => {
    vi.mocked(startScan).mockResolvedValueOnce(running)
    vi.mocked(scanStatus).mockRejectedValueOnce('temporary').mockResolvedValueOnce({ ...running, phase: 'completed' })
    render(<ScannerPanel />)

    await select()
    await tick(250)
    expect(screen.getByRole('alert').textContent).toContain('Reintentando')
    await tick(250)
    expect(screen.queryByRole('alert')).toBeNull()
    expect(screen.getByRole('status').textContent).toBe('Escaneo completado.')
  })
})
