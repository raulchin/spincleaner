import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { PlaybackProvider } from './PlaybackProvider'
import { TrackButton } from './TrackButton'
import { controlPlayback, idle, loadPlayback, watchPlayback } from './playbackApi'
import type { PlaybackState } from './playbackApi'

vi.mock('./playbackApi', async importOriginal => ({
  ...await importOriginal<typeof import('./playbackApi')>(),
  watchPlayback: vi.fn().mockResolvedValue(undefined),
  loadPlayback: vi.fn().mockResolvedValue(undefined),
  controlPlayback: vi.fn().mockResolvedValue(undefined),
}))

const playing: PlaybackState = {
  ...idle, sessionId: 13, track: { scanId: 4, fileId: 2 }, label: 'Sintética',
  phase: 'playing', positionMs: 1500, durationMs: 9000, seekable: true,
}

beforeEach(() => vi.clearAllMocks())
afterEach(cleanup)

async function setup() {
  render(<PlaybackProvider>
    <TrackButton scanId={4} fileId={2} path="sintética.wav" />
    <TrackButton scanId={4} fileId={3} path="segunda.mp3" />
    <TrackButton scanId={4} fileId={4} path="última.flac" />
    <TrackButton scanId={5} fileId={2} path="otro-escaneo.wav" />
  </PlaybackProvider>)
  await act(async () => { await Promise.resolve() })
  const onState = vi.mocked(watchPlayback).mock.calls[0]?.[0]
  return {
    bar: within(screen.getByRole('complementary', { name: 'Reproductor' })),
    state: (state: PlaybackState) => act(() => onState?.(state)),
  }
}

const click = (element: HTMLElement) => act(async () => { fireEvent.click(element) })

it('carga solo con identificadores y controla exclusivamente la sesión recibida', async () => {
  const { bar, state } = await setup()
  const play = bar.getByRole<HTMLButtonElement>('button', { name: 'Reproducir' })
  expect(play.disabled).toBe(true)
  expect(play.querySelector('[data-icon="play"]')).not.toBeNull()
  const track = screen.getByRole('button', { name: 'Reproducir: sintética.wav' })
  expect(track.getAttribute('data-tooltip')).toBe('Reproducir')
  await click(track)
  expect(loadPlayback).toHaveBeenCalledExactlyOnceWith({ scanId: 4, fileId: 2 })

  state(playing)
  expect(bar.getByText('0:01 / 0:09')).toBeDefined()
  await click(bar.getByRole('button', { name: 'Pausar' }))
  expect(bar.getByRole('button', { name: 'Pausar' }).querySelector('[data-icon="pause"]')).not.toBeNull()
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'pause' })
  state({ ...playing, phase: 'paused' })
  await click(bar.getByRole('button', { name: 'Reproducir' }))
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'play' })
  await act(async () => fireEvent.change(bar.getByRole('slider', { name: 'Volumen' }), { target: { value: '0' } }))
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'volume', value: 0 })
  await click(bar.getByRole('button', { name: 'Detener' }))
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'stop' })
})

it('mantiene ajustable el deslizador y envía solo el último nivel pendiente', async () => {
  const { bar, state } = await setup()
  const slider = bar.getByRole<HTMLInputElement>('slider', { name: 'Volumen' })
  expect(slider.disabled).toBe(true)
  expect(bar.queryByRole('combobox')).toBeNull()
  state(playing)

  let release!: () => void
  vi.mocked(controlPlayback).mockReturnValueOnce(new Promise<void>(resolve => { release = resolve }))
  for (const value of ['63', '81', '0']) {
    fireEvent.change(slider, { target: { value } })
    expect(slider.disabled).toBe(false)
    expect(slider.value).toBe(value)
  }
  expect(slider.getAttribute('aria-valuetext')).toBe('Silencio')
  expect(controlPlayback).toHaveBeenCalledExactlyOnceWith(13, { action: 'volume', value: 63 })
  state({ ...playing, volume: 63 })
  expect(slider.value).toBe('0')
  await act(async () => { release() })
  expect(controlPlayback).toHaveBeenCalledTimes(2)
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'volume', value: 0 })
  state({ ...playing, volume: 0 })
  expect(slider.value).toBe('0')
})

it('la fila activa muestra pausa y controla la sesión sin recargar la pista', async () => {
  const { state } = await setup()
  const row = (action: string) => screen.getByRole('button', { name: `${action}: sintética.wav` })
  state({ ...playing, phase: 'loading' })
  expect(row('Reproducir').querySelector('[data-icon="play"]')).not.toBeNull()

  state(playing)
  expect(row('Pausar').querySelector('[data-icon="pause"]')).not.toBeNull()
  expect(row('Pausar').getAttribute('data-tooltip')).toBe('Pausar')
  expect(screen.getByRole('button', { name: 'Reproducir: otro-escaneo.wav' })).toBeDefined()
  await click(row('Pausar'))
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'pause' })
  state({ ...playing, phase: 'paused' })
  await click(row('Reproducir'))
  expect(controlPlayback).toHaveBeenLastCalledWith(13, { action: 'play' })
  expect(loadPlayback).not.toHaveBeenCalled()
})

it('quita el icono de pausa al cambiar, terminar, detener o fallar la pista', async () => {
  const { state } = await setup()
  for (const phase of ['ended', 'stopped', 'failed'] as const) {
    state(playing)
    expect(screen.getByRole('button', { name: 'Pausar: sintética.wav' })).toBeDefined()
    state({ ...playing, phase })
    expect(screen.queryByRole('button', { name: /^Pausar:/ })).toBeNull()
  }
  state({ ...playing, sessionId: 14, track: { scanId: 4, fileId: 3 } })
  expect(screen.getByRole('button', { name: 'Reproducir: sintética.wav' })).toBeDefined()
  expect(screen.getByRole('button', { name: 'Pausar: segunda.mp3' })).toBeDefined()
})

it('recupera el nivel confirmado si falla el ajuste de volumen', async () => {
  const { bar, state } = await setup()
  state(playing)
  vi.mocked(controlPlayback).mockRejectedValueOnce('busy')
  const slider = bar.getByRole<HTMLInputElement>('slider', { name: 'Volumen' })
  await act(async () => fireEvent.change(slider, { target: { value: '100' } }))
  expect(slider.value).toBe(String(playing.volume))
  expect(slider.disabled).toBe(false)
  expect(bar.getByRole('alert').textContent).toContain('ocupado')
})

it('confirma la posición una vez y explica los formatos sin búsqueda', async () => {
  const { bar, state } = await setup()
  const position = () => bar.getByRole<HTMLInputElement>('slider', { name: /^Posición/ })
  state(playing)
  await act(async () => fireEvent.change(position(), { target: { value: '30' } }))
  expect(controlPlayback).not.toHaveBeenCalled()
  await click(bar.getByRole('button', { name: 'Ir a posición' }))
  expect(controlPlayback).toHaveBeenCalledExactlyOnceWith(13, { action: 'seek', value: 3000 })
  state({ ...playing, seekable: false, phase: 'failed', error: 'unsupportedFormat' })
  expect(position().disabled).toBe(true)
  expect(bar.getByRole('alert').textContent).toContain('no es compatible')
})

it('al cambiar rápido conserva como máximo la última pista pendiente', async () => {
  await setup()
  let release!: () => void
  vi.mocked(loadPlayback).mockReturnValueOnce(new Promise<void>(resolve => { release = resolve }))
  await click(screen.getByRole('button', { name: 'Reproducir: sintética.wav' }))
  await click(screen.getByRole('button', { name: 'Reproducir: segunda.mp3' }))
  await click(screen.getByRole('button', { name: 'Reproducir: última.flac' }))
  expect(loadPlayback).toHaveBeenCalledTimes(1)
  await act(async () => { release() })
  expect(loadPlayback).toHaveBeenCalledTimes(2)
  expect(loadPlayback).toHaveBeenLastCalledWith({ scanId: 4, fileId: 4 })
})
