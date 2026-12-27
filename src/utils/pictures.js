import { convertFileSrc } from '@tauri-apps/api/core'
import { startup } from './startup.js'

/** The address of an imported game picture, such as "ships/wolf/wolf_base.png". */
export function pictureUrl(sprite) {
  const folder = startup.picturesFolder
  const separator = folder.includes('\\') ? '\\' : '/'
  return convertFileSrc([folder, ...sprite.split('/')].join(separator))
}
