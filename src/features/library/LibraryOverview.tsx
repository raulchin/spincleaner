export function LibraryOverview() {
  return (
    <main id="workspace" className="workspace" tabIndex={-1}>
      <div className="workspace-content mx-auto grid gap-8">
        <div className="grid gap-2">
          <p className="eyebrow">Espacio de trabajo</p>
          <h1>Biblioteca</h1>
          <p className="description">Un espacio local para revisar duplicados musicales.</p>
        </div>

        <ScannerPanel />
      </div>
    </main>
  )
}
import { ScannerPanel } from './ScannerPanel'
