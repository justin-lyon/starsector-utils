import { useHoveredItemStore } from '../stores/hoveredItem.js'

// The element whose item is showing.
let owner = null
const show = (el, event) => {
  if (!el.itemInfo?.id) return
  owner = el
  useHoveredItemStore().item = { ...el.itemInfo, x: event.clientX, y: event.clientY }
}
export const hideItemInfo = () => {
  owner = null
  useHoveredItemStore().item = null
}
const hideFor = (el) => owner === el && hideItemInfo()

/** v-item-info="{ kind, id, ship, fit }" shows details at the cursor while it's over the element. */
export const vItemInfo = {
  mounted(el, { value }) {
    el.itemInfo = value
    el.addEventListener('mouseenter', (event) => show(el, event))
    el.addEventListener('mousemove', (event) => {
      if (owner !== el) return
      const hovered = useHoveredItemStore()
      hovered.item = { ...hovered.item, x: event.clientX, y: event.clientY }
    })
    el.addEventListener('mouseleave', () => hideFor(el))
    // Get out of the way of a click, such as one that opens a list.
    el.addEventListener('mousedown', () => hideFor(el))
  },
  updated(el, { value }) {
    el.itemInfo = value
    // The page redraws often, so only react when the item itself changed.
    if (owner !== el) return
    const hovered = useHoveredItemStore()
    if (value?.id === hovered.item.id) return
    if (value?.id) hovered.item = { ...value, x: hovered.item.x, y: hovered.item.y }
    else hideItemInfo()
  },
  beforeUnmount: hideFor,
}
