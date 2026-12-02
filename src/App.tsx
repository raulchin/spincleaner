import { LibraryOverview } from './features/library/LibraryOverview'

export function App() {
  return (
    <>
      <a className="skip-link" href="#workspace">Saltar al contenido</a>
      <div className="app-shell grid min-h-dvh">
        <header className="app-brand flex items-center gap-3">
          <span className="brand-mark grid shrink-0 place-items-center" aria-hidden="true">
            <svg width="23" height="23" viewBox="0 0 24 24" fill="none" focusable="false">
              <circle cx="12" cy="12" r="8.5" stroke="currentColor" strokeWidth="1.5" />
              <circle cx="12" cy="12" r="2" fill="currentColor" />
              <path d="M12 6.8a5.2 5.2 0 0 1 5.2 5.2M12 17.2A5.2 5.2 0 0 1 6.8 12"
                stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            </svg>
          </span>
          <div>
            <p className="brand-name">SpinCleaner</p>
            <p className="brand-caption">Biblioteca musical</p>
          </div>
        </header>
        <LibraryOverview />
      </div>
    </>
  )
}
