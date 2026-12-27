// Entering a filled search box selects its text, so typing starts a new search instead of adding to it.
// It waits until the click or focus has finished, because that moves the cursor.
export const selectText = (event) => {
  const box = event.currentTarget
  setTimeout(() => {
    const input = document.activeElement
    if (box.contains(input)) input.select?.()
  })
}
