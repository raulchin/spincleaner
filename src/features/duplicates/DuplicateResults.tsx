import { MatchesTable } from './MatchesTable'
import { bytesLabel } from './format'
import type { DuplicateReport } from './types'

const numbers = new Intl.NumberFormat('es')

export function DuplicateResults({ root, report }: { root: string; report: DuplicateReport }) {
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
      <MatchesTable kind="exact" groups={exact} location={location} />
      <MatchesTable kind="possible" groups={possible} location={location} />
    </section>
  )
}
