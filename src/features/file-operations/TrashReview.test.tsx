import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterAll, afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest'
import { TrashReview } from './TrashReview'
import { applyTrash, discardTrash, previewTrash } from './trashApi'
import type { TrashBatch, TrashPreview } from './trashApi'
import { DuplicateResults } from '../duplicates/DuplicateResults'
import type { DuplicateReport, MatchFile } from '../duplicates/types'
import type { ScanSnapshot } from '../library/scannerApi'

vi.mock('./trashApi', async importOriginal => ({
  ...await importOriginal<typeof import('./trashApi')>(),
  applyTrash: vi.fn(), discardTrash: vi.fn(), previewTrash: vi.fn(),
}))

const preview: TrashPreview = {
  token: 'plan-test',
  items: [{ id: 1, path: '/fixture/set/a.wav' }, { id: 2, path: '/fixture/set/b.wav' }],
}
const snapshot: ScanSnapshot = {
  id: 7, root: '/fixture', recursive: true, phase: 'completed', error: null, trashAvailable: true,
  report: {
    filesSeen: 2, candidates: 2, symlinksSkipped: 0, hardlinkEntries: 0, warningCount: 0,
    bytesWithoutHardlinks: '8', files: [], warnings: [], analysisTotal: 3, analysisProcessed: 3, duplicates: null,
  },
}

const dialogPrototype = HTMLDialogElement.prototype
const dialogMethods = ['showModal', 'close'] as const
const originalMethods = dialogMethods.map(name => Object.getOwnPropertyDescriptor(dialogPrototype, name))

beforeAll(() => {
  // jsdom no implementa la capa modal del navegador.
  Object.defineProperties(dialogPrototype, {
    showModal: { configurable: true, value(this: HTMLDialogElement) { this.setAttribute('open', '') } },
    close: { configurable: true, value(this: HTMLDialogElement) { this.removeAttribute('open') } },
  })
})
afterAll(() => dialogMethods.forEach((name, index) => {
  const descriptor = originalMethods[index]
  if (descriptor) Object.defineProperty(dialogPrototype, name, descriptor)
  else Reflect.deleteProperty(dialogPrototype, name)
}))

beforeEach(() => {
  vi.resetAllMocks()
  vi.mocked(previewTrash).mockResolvedValue(preview)
  vi.mocked(discardTrash).mockResolvedValue(undefined)
})
afterEach(cleanup)

const click = (element: HTMLElement) => act(async () => { fireEvent.click(element) })
const reviewButton = () => screen.getByRole<HTMLButtonElement>('button', { name: 'Revisar envío a la papelera' })

it('permite cancelar la vista previa sin ejecutar la papelera', async () => {
  render(<TrashReview scanId={7} selected={[1, 2]} onUpdate={vi.fn()} />)
  await click(reviewButton())
  expect(previewTrash).toHaveBeenCalledExactlyOnceWith(7, [1, 2])
  const dialog = within(screen.getByRole('dialog', { name: 'Enviar a la papelera: 2 archivos' }))
  expect(dialog.getByText('/fixture/set/a.wav')).toBeDefined()
  expect(dialog.getByText('/fixture/set/b.wav')).toBeDefined()
  expect(dialog.getByText(/Mover pistas puede romper referencias en Rekordbox/)).toBeDefined()
  expect(dialog.getByRole<HTMLButtonElement>('button', { name: 'Confirmar envío a la papelera' }).disabled).toBe(true)
  await click(dialog.getByRole('button', { name: 'Cancelar' }))
  expect(discardTrash).toHaveBeenCalledExactlyOnceWith(7, 'plan-test')
  expect(applyTrash).not.toHaveBeenCalled()
  expect(screen.queryByRole('dialog')).toBeNull()
})

it('requiere revisar referencias y muestra éxito y fallo parciales con sus rutas', async () => {
  const update = vi.fn()
  const batch: TrashBatch = {
    snapshot, outcomes: [
      { item: preview.items[0]!, moved: true, error: null },
      { item: preview.items[1]!, moved: false, error: 'noVerifiedCopy' },
    ],
  }
  vi.mocked(applyTrash).mockResolvedValueOnce(batch)
  render(<TrashReview scanId={7} selected={[1, 2]} onUpdate={update} />)
  await click(reviewButton())
  const dialog = within(screen.getByRole('dialog'))
  await click(dialog.getByRole('checkbox'))
  expect(applyTrash).not.toHaveBeenCalled()
  await click(dialog.getByRole('button', { name: 'Confirmar envío a la papelera' }))
  expect(applyTrash).toHaveBeenCalledExactlyOnceWith(7, 'plan-test', true)
  expect(update).toHaveBeenCalledExactlyOnceWith(snapshot)
  expect(screen.getByRole('status').textContent).toContain('1 de 2')
  expect(screen.getByText(/No queda otra copia verificable/)).toBeDefined()
})

it('explica el bloqueo de última copia sin abrir diálogo', async () => {
  vi.mocked(previewTrash).mockRejectedValueOnce('lastCopy')
  render(<TrashReview scanId={7} selected={[1, 2]} onUpdate={vi.fn()} />)
  await click(reviewButton())
  expect(screen.getByRole('alert').textContent).toContain('Deja al menos una copia')
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(applyTrash).not.toHaveBeenCalled()
})

it('solo ofrece la operación en la tabla exacta y nunca preselecciona', async () => {
  const file: MatchFile = { id: 1, path: 'a.wav', copyable: true, sizeBytes: '4', hardlinked: false, metadata: {
    title: null, artist: null, durationMs: null, bitrateKbps: null, sampleRateHz: null, channels: null,
  } }
  const report: DuplicateReport = {
    rootCopyable: true, separator: '/', indexed: 3, analyzed: 3, omitted: 0, aliases: 0, hashed: 2,
    recoverableBytes: '4', exact: [{ files: [file, { ...file, id: 2, path: 'b.wav' }], recoverableBytes: '4' }],
    possible: [{ files: [file, { ...file, id: 3, path: 'c.wav' }] }],
  }
  render(<DuplicateResults root="/fixture" report={report} scanId={7} onTrash={vi.fn()} />)
  const exact = within(screen.getByRole('region', { name: 'Duplicados exactos' }))
  const possible = within(screen.getByRole('region', { name: 'Posibles coincidencias por metadatos' }))
  expect(reviewButton().disabled).toBe(true)
  expect(possible.queryByRole('button', { name: /papelera/ })).toBeNull()
  await click(possible.getByRole('checkbox', { name: 'Seleccionar /fixture/c.wav' }))
  expect(reviewButton().disabled).toBe(true)
  await click(exact.getByRole('checkbox', { name: 'Seleccionar /fixture/b.wav' }))
  await click(reviewButton())
  expect(previewTrash).toHaveBeenCalledExactlyOnceWith(7, [2])
})
