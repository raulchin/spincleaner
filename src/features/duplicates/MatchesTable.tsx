import { Fragment, useMemo, useState } from 'react'
import {
  createColumnHelper, flexRender, getCoreRowModel, getFilteredRowModel,
  getPaginationRowModel, getSortedRowModel, useReactTable,
} from '@tanstack/react-table'
import type { SortingState } from '@tanstack/react-table'
import type { AudioMetadata, MatchFile, MatchGroup } from './types'
import { bytesLabel } from './format'
import { TrackButton } from '../playback/TrackButton'
import { TrashReview } from '../file-operations/TrashReview'
import { locationMessage, openFileLocation } from '../file-operations/locationApi'
import type { ScanSnapshot } from '../library/scannerApi'
import { CopyIcon, SearchIcon } from '../../components/ActionIcons'

type Kind = 'exact' | 'possible'
interface Location {
  root: string
  separator: string
  rootCopyable: boolean
}
interface Item {
  file: MatchFile
  path: string
  group: number
  groupSize: number
  recoverable: string | null | undefined
  reference: boolean
}

const column = createColumnHelper<Item>()
const searchable = (value: string) => value.normalize('NFC').toLowerCase()
const selectionName = (item: Item) => `Seleccionar ${item.path}`

function rowsFor(groups: MatchGroup[], root: string, separator: string, exact: boolean): Item[] {
  const prefix = root.endsWith(separator) ? root : `${root}${separator}`
  return groups.flatMap(({ files, recoverableBytes }, group) => files.map((file, index) => ({
    file, path: `${prefix}${file.path}`, group, groupSize: files.length, recoverable: recoverableBytes,
    reference: exact && index === 0,
  })))
}

function MetadataCell({ info }: { info: AudioMetadata }) {
  const duration = info.durationMs == null ? '—' : `${(info.durationMs / 1000).toLocaleString('es')} s`
  const bitrate = info.bitrateKbps == null ? '—' : `${info.bitrateKbps} kb/s`
  const frequency = info.sampleRateHz == null ? '—' : `${info.sampleRateHz.toLocaleString('es')} Hz`
  const channels = info.channels == null ? '—' : `${info.channels} canales`
  return (
    <span className="match-metadata">
      <bdi>{info.artist ?? 'Artista no disponible'}</bdi>
      <span aria-hidden="true"> · </span>
      <bdi>{info.title ?? 'Título no disponible'}</bdi>
      <span className="description"> · {duration} · {bitrate} · {frequency} · {channels}</span>
    </span>
  )
}

const columns = [
  column.display({
    id: 'select', header: 'Revisar',
    cell: ({ row }) => <input
      aria-label={selectionName(row.original)} type="checkbox"
      checked={row.getIsSelected()} onChange={row.getToggleSelectedHandler()}
    />,
  }),
  column.accessor('path', {
    header: 'Ruta completa',
    cell: ({ row, getValue }) => <>
      <bdi>{getValue()}</bdi>
      {row.original.reference && <span className="match-note">Referencia sugerida</span>}
      {row.original.file.hardlinked && <span className="match-note">Con enlaces duros</span>}
      {!row.original.file.copyable && <span className="match-note">Ruta no representable como texto exacto</span>}
    </>,
  }),
  column.display({ id: 'metadata', header: 'Metadatos', cell: ({ row }) => <MetadataCell info={row.original.file.metadata} /> }),
  column.display({ id: 'size', header: 'Tamaño lógico', cell: ({ row }) => bytesLabel(row.original.file.sizeBytes) }),
  column.accessor('group', { header: 'Grupo', sortingFn: (a, b) =>
    a.original.group - b.original.group || a.original.file.id - b.original.file.id }),
  column.accessor('groupSize', { header: 'Archivos del grupo', sortingFn: (a, b) =>
    a.original.groupSize - b.original.groupSize || b.original.group - a.original.group ||
    b.original.file.id - a.original.file.id }),
]

export function MatchesTable({ kind, groups, location, scanId, onTrash }: {
  kind: Kind; groups: MatchGroup[]; location: Location; scanId: number | undefined
  onTrash?: ((snapshot: ScanSnapshot) => void) | undefined
}) {
  const { root, separator, rootCopyable } = location
  const exact = kind === 'exact'
  const title = exact ? 'Duplicados exactos' : 'Posibles coincidencias por metadatos'
  const id = `matches-${kind}`
  const data = useMemo(() => rowsFor(groups, root, separator, exact), [groups, root, separator, exact])
  const [filter, setFilter] = useState('')
  const [sorting, setSorting] = useState<SortingState>([{ id: 'group', desc: false }])
  const [clipboard, setClipboard] = useState('')
  const [openingFolder, setOpeningFolder] = useState(false)
  const [folderError, setFolderError] = useState('')
  // La biblioteca de tablas necesita conservar su instancia; no se usa React Compiler.
  // eslint-disable-next-line react-hooks/incompatible-library
  const table = useReactTable({
    data, columns, state: { globalFilter: filter, sorting },
    onGlobalFilterChange: setFilter, onSortingChange: setSorting,
    getRowId: row => String(row.file.id),
    globalFilterFn: (row, _, term: string) => {
      const { path, file: { metadata } } = row.original
      const query = searchable(term.trim())
      return [path, metadata.title, metadata.artist].some(text => text && searchable(text).includes(query))
    },
    getColumnCanGlobalFilter: col => col.id === 'path',
    initialState: { pagination: { pageIndex: 0, pageSize: 25 }, columnVisibility: { group: false, groupSize: false } },
    getCoreRowModel: getCoreRowModel(), getFilteredRowModel: getFilteredRowModel(),
    getSortedRowModel: getSortedRowModel(), getPaginationRowModel: getPaginationRowModel(),
  })
  const rows = table.getRowModel().rows
  const pages = table.getPageCount()
  const selected = Object.keys(table.getState().rowSelection).length
  const trash = exact && scanId !== undefined && onTrash

  async function copy(item: Item) {
    try {
      await navigator.clipboard.writeText(item.path)
      setClipboard(`Ruta copiada: ${item.path}`)
    } catch {
      setClipboard('No se pudo copiar. Puedes seleccionar el texto de la ruta.')
    }
  }

  async function openFolder(fileId: number) {
    if (scanId === undefined || openingFolder) return
    setOpeningFolder(true)
    setFolderError('')
    try {
      await openFileLocation(scanId, fileId)
    } catch (error) {
      setFolderError(locationMessage(error))
    } finally {
      setOpeningFolder(false)
    }
  }

  return <section className="match-set grid gap-3" aria-labelledby={id}>
    <h3 id={id}>{title}</h3>
    <p className="description">{exact
      ? 'Mismo tamaño y BLAKE3 completo. La primera ruta de cada grupo es una referencia sugerida por orden estable, no por calidad. El ahorro es orientativo.'
      : 'Mismo artista y título normalizados. No prueba identidad ni aporta ahorro. Las copias exactas se representan una sola vez en cada grupo.'}</p>
    {groups.length === 0 ? <p>No se encontraron grupos de este tipo.</p> : <>
      <div className="scan-controls">
        <label className="grid gap-1">Filtrar por ruta, artista o título
          <input className="match-field" type="search" value={filter} onChange={event => setFilter(event.target.value)} />
        </label>
        <label className="grid gap-1">Ordenar grupos
          <select className="match-field" value={sorting[0]?.id} onChange={event => {
            table.setSorting([{ id: event.target.value, desc: event.target.value === 'groupSize' }])
          }}>
            <option value="group">Orden original</option>
            <option value="groupSize">Más archivos primero</option>
          </select>
        </label>
      </div>
      {selected > 0 && <p>{selected} para revisar. La selección no modifica archivos.</p>}
      {rows.length === 0 ? <p>Ningún archivo coincide con el filtro.</p> :
        <div className="match-scroll" tabIndex={0} role="region" aria-label={`Tabla: ${title}`}>
          <table className="match-table" aria-labelledby={id}>
            <thead>{table.getHeaderGroups().map(header => <tr key={header.id}>
              {header.headers.map(cell => <th scope="col" key={cell.id}>{flexRender(cell.column.columnDef.header, cell.getContext())}</th>)}
              <th scope="col">Ruta</th>
            </tr>)}</thead>
            <tbody>{rows.map((row, index) => {
              const item = row.original
              return <Fragment key={row.id}>
                {rows[index - 1]?.original.group !== item.group &&
                  <tr className="match-group"><td colSpan={5}>
                    Grupo {item.group + 1} · {item.groupSize} archivos{exact && ` · Ahorro estimado: ${bytesLabel(item.recoverable)}`}
                  </td></tr>}
                <tr>
                  {row.getVisibleCells().map(cell => <td key={cell.id}>{flexRender(cell.column.columnDef.cell, cell.getContext())}</td>)}
                  <td><div className="match-actions">
                    <button className="scan-button icon-button" type="button"
                      disabled={!rootCopyable || !item.file.copyable} title="Copiar" data-tooltip="Copiar"
                      aria-label={`Copiar ruta: ${item.path}`} onClick={() => { void copy(item) }}><CopyIcon /></button>
                     {scanId !== undefined && <>
                       <TrackButton scanId={scanId} fileId={item.file.id} path={item.path} />
                       <button className="scan-button icon-button location-button" type="button"
                         disabled={openingFolder} title="Abrir carpeta" data-tooltip="Abrir carpeta"
                         aria-label={`Abrir carpeta de: ${item.path}`}
                         onClick={() => { void openFolder(item.file.id) }}><SearchIcon /></button>
                     </>}
                  </div></td>
                </tr>
              </Fragment>
            })}</tbody>
          </table>
        </div>}
      {pages > 1 && <nav className="scan-controls" aria-label={`Páginas: ${title}`}>
        <button className="scan-button" type="button" disabled={!table.getCanPreviousPage()} onClick={() => table.previousPage()}>Anterior</button>
        <p role="status">Página {table.getState().pagination.pageIndex + 1} de {pages}</p>
        <button className="scan-button" type="button" disabled={!table.getCanNextPage()} onClick={() => table.nextPage()}>Siguiente</button>
      </nav>}
      <p role="status" className="scan-status scan-path">{clipboard}</p>
      {folderError && <p role="alert" className="scan-error">{folderError}</p>}
    </>}
    {trash && <TrashReview scanId={scanId} hasExactGroups={groups.length > 0} selected={Object.entries(table.getState().rowSelection)
      .filter(([, chosen]) => chosen).map(([key]) => Number(key))}
      onUpdate={snapshot => { table.resetRowSelection(); onTrash(snapshot) }} />}
  </section>
}
