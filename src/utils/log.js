import { error } from '@tauri-apps/plugin-log'

/** Write a problem to the app's log file, and the console. `what` says what the app was doing. */
export function logError(what, reason) {
  console.error(what, reason)
  const detail =
    reason instanceof Error
      ? reason.stack?.includes(reason.message)
        ? reason.stack
        : `${reason.message}\n${reason.stack ?? ''}`
      : String(reason)
  error(`${what}: ${detail.trim()}`).catch(() => {})
}

/** Log what nothing else caught. */
export function logUncaughtErrors() {
  window.addEventListener('error', (event) =>
    logError('Uncaught error', event.error ?? event.message),
  )
  window.addEventListener('unhandledrejection', (event) =>
    logError('Unhandled rejection', event.reason),
  )
}
