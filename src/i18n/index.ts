import { ref } from 'vue'

import en from './en'
import ja from './ja'
import zh from './zh'

const dictionaries = { zh, en, ja } as const

export type Lang = keyof typeof dictionaries
export type I18nDict = typeof zh

const currentLang = ref<Lang>('zh')

export function setLang(lang: Lang) {
  currentLang.value = lang
}

export function getLang(): Lang {
  return currentLang.value
}

export function useI18n() {
  return {
    t: (key: string): string => {
      const parts = key.split('.')
      let node: unknown = dictionaries[currentLang.value]

      for (const part of parts) {
        if (!node || typeof node !== 'object' || !(part in node)) {
          return key
        }

        node = (node as Record<string, unknown>)[part]
      }

      return typeof node === 'string' ? node : key
    },
    lang: currentLang,
  }
}
