<template>
  <div v-if="captionStore.current" class="caption-root">
    <div class="caption-box">
      <span v-if="configStore.config.caption_style.show_prev && captionStore.previous" class="caption-prev">
        {{ captionStore.previous.text }}
      </span>
      <span class="caption-main">
        {{ captionStore.current.text }}<span class="cursor" />
      </span>
      <span
        v-if="configStore.config.caption_style.show_translation && captionStore.current.translation"
        class="caption-trans"
      >
        {{ captionStore.current.translation }}
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useCaptionStore } from '../stores/caption'
import { useConfigStore } from '../stores/config'

const captionStore = useCaptionStore()
const configStore = useConfigStore()
</script>

<style scoped>
.caption-root {
  display: flex;
  justify-content: center;
  align-items: flex-end;
  width: 100%;
  padding: 0 12px 12px;
}

.caption-box {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  max-width: var(--cap-max-width);
  background: color-mix(in srgb, var(--cap-bg-color) calc(var(--cap-bg-opacity) * 100%), transparent);
  backdrop-filter: var(--cap-blur);
  -webkit-backdrop-filter: var(--cap-blur);
  border-radius: var(--cap-radius);
  padding: var(--cap-pad-v) var(--cap-pad-h);
  text-align: center;
}

.caption-prev {
  font-family: var(--cap-font-family);
  font-size: calc(var(--cap-font-size) * 0.75);
  font-weight: var(--cap-font-weight);
  color: var(--cap-text-color);
  opacity: var(--cap-prev-opacity);
  display: block;
  margin-bottom: 2px;
}

.caption-main {
  font-family: var(--cap-font-family);
  font-size: var(--cap-font-size);
  font-weight: var(--cap-font-weight);
  color: var(--cap-text-color);
  display: block;
}

.caption-trans {
  font-family: var(--cap-font-family);
  font-size: calc(var(--cap-font-size) * 0.75);
  color: var(--cap-trans-color);
  display: block;
  margin-top: 2px;
}

.cursor {
  display: inline-block;
  width: 1.5px;
  height: 0.85em;
  background: currentColor;
  vertical-align: middle;
  margin-left: 2px;
  border-radius: 1px;
  animation: blink 1.1s ease-in-out infinite;
}

@keyframes blink {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0;
  }
}
</style>
