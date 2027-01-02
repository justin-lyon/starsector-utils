import { onBeforeUnmount, ref, watch } from 'vue'
import Sortable from 'sortablejs'
import { hideItemInfo } from '../directives/itemInfo.js'

/**
 * Lets the player put the items of a list in a new order. `list` is a ref to the element, and
 * `items` a ref to what's in it, each with an id and a name. `onSort` gets all the ids in their new
 * order. Returns `move`, for moving an item without dragging it, and `moved`, which says what the
 * last move did, for screen readers.
 */
export function useSortable(list, items, onSort) {
  const moved = ref('')
  function move(from, to) {
    const order = items.value.map((item) => item.id)
    const item = items.value[from]
    if (!item || to < 0 || to >= order.length) return
    order.splice(to, 0, ...order.splice(from, 1))
    moved.value = `${item.name} is now ${to + 1} of ${order.length}.`
    onSort(order)
  }

  let sortable = null
  let next = null

  const stop = () => (sortable?.destroy(), (sortable = null))
  watch(
    list,
    (el) => {
      stop()
      if (!el) return
      sortable = Sortable.create(el, {
        animation: 150,
        // Tauri takes over the browser's own drag and drop on Windows, so don't use it.
        forceFallback: true,
        // Put the copy that follows the mouse above everything else.
        fallbackOnBody: true,
        // A click that moves a little is still a click.
        fallbackTolerance: 5,
        // On a touch screen, a quick swipe scrolls and a longer press drags.
        delay: 200,
        delayOnTouchOnly: true,
        // Buttons still work as buttons, apart from the drag handle.
        filter: 'button:not(.drag-handle), a.v-btn, input',
        preventOnFilter: false,
        ghostClass: 'drag-place',
        fallbackClass: 'drag-copy',
        onChoose: ({ item }) => (next = item.nextSibling),
        onStart() {
          hideItemInfo()
          el.classList.add('dragging')
        },
        onEnd({ item, oldDraggableIndex, newDraggableIndex }) {
          el.classList.remove('dragging')
          if (oldDraggableIndex === newDraggableIndex) return
          // Vue keeps track of where each element is, so put this back and let Vue move it.
          el.insertBefore(item, next)
          move(oldDraggableIndex, newDraggableIndex)
        },
      })
    },
    { flush: 'post' },
  )
  onBeforeUnmount(stop)
  return { move, moved }
}
