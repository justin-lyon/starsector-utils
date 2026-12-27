import { shallowRef } from 'vue'

/** What the mouse is over: { kind: 'weapon' | 'wing' | 'hullmod', id, ship, fit, builtIn, x, y }, or null. */
export const hovered = shallowRef(null)

let owner = null
const show = (el, event) => {
  if (!el.itemInfo?.id) return
  owner = el
  hovered.value = { ...el.itemInfo, x: event.clientX, y: event.clientY }
}
export const hideItemInfo = () => {
  owner = null
  hovered.value = null
}
const hideFor = (el) => owner === el && hideItemInfo()

/** v-item-info="{ kind, id, ship, fit }" shows details at the cursor while it's over the element. */
export const vItemInfo = {
  mounted(el, { value }) {
    el.itemInfo = value
    el.addEventListener('mouseenter', (event) => show(el, event))
    el.addEventListener('mousemove', (event) => {
      if (owner === el) hovered.value = { ...hovered.value, x: event.clientX, y: event.clientY }
    })
    el.addEventListener('mouseleave', () => hideFor(el))
    // Get out of the way of a click, such as one that opens a list.
    el.addEventListener('mousedown', () => hideFor(el))
  },
  updated(el, { value }) {
    el.itemInfo = value
    // The page redraws often, so only react when the item itself changed.
    if (owner !== el || value?.id === hovered.value.id) return
    if (value?.id) hovered.value = { ...value, x: hovered.value.x, y: hovered.value.y }
    else hideItemInfo()
  },
  beforeUnmount: hideFor,
}
