import { createVuetify } from 'vuetify'
import { aliases, mdi } from 'vuetify/iconsets/mdi-svg'

export const vuetify = createVuetify({
  icons: { defaultSet: 'mdi', aliases, sets: { mdi } },
  theme: {
    defaultTheme: 'sector',
    themes: {
      sector: {
        dark: true,
        colors: {
          background: '#0e1416',
          surface: '#171e21',
          'surface-variant': '#3f484b',
          'on-surface-variant': '#bfc8cb',
          primary: '#8bd3e6',
          'on-primary': '#003640',
          secondary: '#f2bd6b',
          'on-secondary': '#432c00',
          error: '#ffb4ab',
        },
      },
    },
  },
  defaults: {
    VBtn: { rounded: 'pill' },
    VTextField: {
      variant: 'outlined',
      density: 'comfortable',
      hideDetails: 'auto',
      color: 'primary',
    },
    VAutocomplete: {
      variant: 'outlined',
      density: 'comfortable',
      hideDetails: 'auto',
      color: 'primary',
    },
    VSelect: { variant: 'outlined', density: 'comfortable', hideDetails: 'auto', color: 'primary' },
    VSwitch: { color: 'primary', density: 'comfortable', hideDetails: true, inset: true },
  },
})
