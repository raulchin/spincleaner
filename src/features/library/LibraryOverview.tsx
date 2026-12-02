export function LibraryOverview() {
  return (
    <main id="workspace" className="workspace" tabIndex={-1}>
      <div className="workspace-content mx-auto grid gap-8">
        <div className="grid gap-2">
          <p className="eyebrow">Espacio de trabajo</p>
          <h1>Biblioteca</h1>
          <p className="description">Un espacio local para revisar duplicados musicales.</p>
        </div>

        <section className="empty-state grid place-items-center" aria-labelledby="library-empty-title">
          <div className="empty-message mx-auto grid justify-items-center gap-4">
            <svg className="record" width="96" height="96" viewBox="0 0 96 96"
              fill="none" aria-hidden="true" focusable="false">
              <circle cx="48" cy="48" r="44" fill="#171c22" stroke="#3b4c4d" />
              <circle cx="48" cy="48" r="34" stroke="#314043" />
              <circle cx="48" cy="48" r="27" stroke="#314043" />
              <path d="M48 14a34 34 0 0 1 34 34M48 82a34 34 0 0 1-34-34"
                stroke="#82dbbc" strokeWidth="2" strokeLinecap="round" />
              <circle cx="48" cy="48" r="16" fill="#293e39" stroke="#82dbbc" />
              <circle cx="48" cy="48" r="3" fill="#82dbbc" />
            </svg>
            <h2 id="library-empty-title">Sin biblioteca seleccionada</h2>
            <p>La selección de carpetas y el escaneo aún no están disponibles.</p>
          </div>
        </section>
      </div>
    </main>
  )
}
