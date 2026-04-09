import { createRouter, createWebHistory } from 'vue-router'
import CaptionApp from '../caption-window/CaptionApp.vue'
import CaptionRailApp from '../caption-window/CaptionRailApp.vue'
import ControlApp from '../control-window/ControlApp.vue'
import EngineControl from '../control-window/views/EngineControl.vue'
import CaptionLog from '../control-window/views/CaptionLog.vue'
import CaptionStyleEditor from '../control-window/views/CaptionStyleEditor.vue'
import GeneralSetting from '../control-window/views/GeneralSetting.vue'
import AdvancedSetting from '../control-window/views/AdvancedSetting.vue'
import DebugLog from '../control-window/views/DebugLog.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      component: ControlApp,
      children: [
        { path: '', component: EngineControl },
        { path: 'log', component: CaptionLog },
        { path: 'style', component: CaptionStyleEditor },
        { path: 'general', component: GeneralSetting },
        { path: 'advanced', component: AdvancedSetting },
        { path: 'debug', name: 'debug', component: DebugLog },
      ],
    },
    { path: '/caption', component: CaptionApp },
    { path: '/caption-rail', component: CaptionRailApp },
  ],
})
