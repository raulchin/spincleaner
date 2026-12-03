import { MatchesTable } from './MatchesTable'
import { bytesLabel } from './format'
import type { DuplicateReport } from './types'
import type { ScanSnapshot } from '../library/scannerApi'

const numbers = new Intl.NumberFormat('es')

export function DuplicateResults({ root, report, scanId, onTrash }: {
  root: string; report: DuplicateReport; scanId?: number; onTrash?: ((snapshot: ScanSnapshot) => void) | undefined
}) {
  const { exact, possible, indexed, analyzed, omitted, aliases, hashed, recoverableBytes, separator, rootCopyable } = report
  const location = { root, separator, rootCopyable }
  return (
    <section className="grid gap-4" aria-labelledby="duplicate-results">
      <h2 id="duplicate-results">Resultados de coincidencias</h2>
      <dl className="scan-stats">
        <div><dt>Grupos exactos</dt><dd>{numbers.format(exact.length)}</dd></div>
        <div><dt>Grupos posibles</dt><dd>{numbers.format(possible.length)}</dd></div>
        <div><dt>Espacio recuperable estimado</dt><dd>{bytesLabel(recoverableBytes)}</dd></div>
      </dl>
      <p className="description">
        {numbers.format(analyzed)} archivos analizados, {numbers.format(hashed)} hashes completos.
        {aliases > 0 && ` Se agruparon ${numbers.format(aliases)} rutas que apuntan al mismo archivo.`}
      </p>
      {omitted > 0 && <p className="scan-error">Análisis limitado: {numbers.format(indexed)} rutas indexadas y {numbers.format(omitted)} omitidas por el límite de memoria.</p>}
      {!rootCopyable && <p className="description">La ruta de la carpeta no se puede representar como texto exacto.</p>}
      <MatchesTable kind="exact" groups={exact} location={location} scanId={scanId} onTrash={onTrash} />
      <MatchesTable kind="possible" groups={possible} location={location} scanId={scanId} />
    </section>
  )
}
