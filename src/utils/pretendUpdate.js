const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

/** Stands in for a real update while developing, to see how the message looks. It installs nothing. */
export const pretendUpdate = (version) => ({
  version,
  async downloadAndInstall(onEvent) {
    const size = 20
    onEvent({ event: 'Started', data: { contentLength: size } })
    for (let i = 0; i < size; i++) {
      await wait(120)
      onEvent({ event: 'Progress', data: { chunkLength: 1 } })
    }
    onEvent({ event: 'Finished' })
    await wait(1000)
    throw new Error('This is a pretend update, so nothing was installed.')
  },
})
