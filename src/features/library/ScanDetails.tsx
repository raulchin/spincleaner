import type { ScanReport, ScanWarningKind } from './scannerApi'
import { TrackButton } from '../playback/TrackButton'

const integer = new Intl.NumberFormat('es')
const sizeOf = (bytes: string) => `${integer.format(BigInt(bytes))} bytes`
const warnings: Record<ScanWarningKind, string> = {
  permissionDenied: 'Permiso denegado',
  changed: 'La entrada desapareció o cambió durante el recorrido',
  depthLimit: 'Límite de profundidad alcanzado',
  io: 'No se pudo leer la entrada',
  metadataUnavailable: 'No se pudieron leer los metadatos del archivo',
}

export function ScanDetails({ report, active, scanId }: { report: ScanReport; active: boolean; scanId: number }) {
  return (
    <>
      <dl className="scan-stats">
        <div><dt>Archivos revisados</dt><dd>{integer.format(report.filesSeen)}</dd></div>
        <div><dt>Candidatos por extensión</dt><dd>{integer.format(report.candidates)}</dd></div>
        <div><dt>Enlaces simbólicos omitidos</dt><dd>{integer.format(report.symlinksSkipped)}</dd></div>
        <div><dt>Avisos</dt><dd>{integer.format(report.warningCount)}</dd></div>
        <div>
          <dt>Tamaño lógico sin enlaces duros</dt>
          <dd>{report.bytesWithoutHardlinks === null ? 'No disponible' : sizeOf(report.bytesWithoutHardlinks)}</dd>
        </div>
      </dl>
      {!active && <ScanSamples report={report} scanId={scanId} />}
    </>
  )
}

function ScanSamples({ report, scanId }: { report: ScanReport; scanId: number }) {
  return (
    <>
      {report.hardlinkEntries > 0 &&
        <p className="description">{integer.format(report.hardlinkEntries)} candidatos con enlaces duros excluidos del tamaño total.</p>}
      {report.candidates > 0 && <details>
        <summary>Archivos por extensión ({report.files.length} de {integer.format(report.candidates)})</summary>
        <ul className="scan-paths">
          {report.files.map(({ path, sizeBytes, trackId }, index) => <li key={index}>
            <bdi>{path}</bdi> — {sizeOf(sizeBytes)}{' '}
            {trackId !== null && <TrackButton scanId={scanId} fileId={trackId} path={path} />}
          </li>)}
        </ul>
      </details>}
      {report.warningCount > 0 && <details>
        <summary>Avisos ({report.warnings.length} de {integer.format(report.warningCount)})</summary>
        <ul className="scan-paths">
          {report.warnings.map(({ path, kind }, index) => <li key={index}><bdi>{path}</bdi> — {warnings[kind]}</li>)}
        </ul>
      </details>}
    </>
  )
}
