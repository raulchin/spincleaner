const iconProps = {
  'aria-hidden': true,
  focusable: false,
  viewBox: '0 0 24 24',
} as const

export function CopyIcon() {
  return <svg {...iconProps} data-icon="copy" fill="none" stroke="currentColor" strokeWidth="2">
    <rect x="8" y="8" width="11" height="11" rx="2" />
    <path d="M16 8V7a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h1" />
  </svg>
}

export function SearchIcon() {
  return <svg {...iconProps} data-icon="search" fill="none" stroke="currentColor" strokeWidth="2">
    <circle cx="10.5" cy="10.5" r="5.5" />
    <path d="m15 15 4.5 4.5" strokeLinecap="round" />
  </svg>
}

export function PlayIcon() {
  return <svg {...iconProps} data-icon="play" fill="currentColor">
    <path d="M8 5.5v13l10-6.5z" />
  </svg>
}

export function PauseIcon() {
  return <svg {...iconProps} data-icon="pause" fill="currentColor">
    <rect x="7" y="5" width="4" height="14" rx="1" />
    <rect x="13" y="5" width="4" height="14" rx="1" />
  </svg>
}

export function StopIcon() {
  return <svg {...iconProps} data-icon="stop" fill="currentColor">
    <rect x="6" y="6" width="12" height="12" rx="1" />
  </svg>
}

export function SidebarIcon({ expanded }: { expanded: boolean }) {
  return <svg {...iconProps} data-icon="sidebar" fill="none" stroke="currentColor" strokeWidth="1.8">
    <rect x="4" y="5" width="16" height="14" rx="2" />
    <path d="M9 5v14" />
    <path d={expanded ? 'm15 9-3 3 3 3' : 'm12 9 3 3-3 3'} strokeLinecap="round" strokeLinejoin="round" />
  </svg>
}

export function MinimizeIcon() {
  return <svg {...iconProps} data-icon="minimize" fill="none" stroke="currentColor" strokeWidth="1.8">
    <path d="M6 16h12" />
  </svg>
}

export function MaximizeIcon() {
  return <svg {...iconProps} data-icon="maximize" fill="none" stroke="currentColor" strokeWidth="1.8">
    <rect x="6" y="6" width="12" height="12" rx="1" />
  </svg>
}

export function CloseIcon() {
  return <svg {...iconProps} data-icon="close" fill="none" stroke="currentColor" strokeWidth="1.8">
    <path d="m7 7 10 10M17 7 7 17" />
  </svg>
}
