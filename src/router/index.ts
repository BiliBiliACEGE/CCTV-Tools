/** 路由配置：主布局 + 五种来源模式。 */

import { createRouter, createWebHistory } from 'vue-router';

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      component: () => import('@/layouts/MainLayout.vue'),
      children: [
        { path: '', redirect: '/search' },
        {
          path: 'search',
          name: 'search',
          component: () => import('@/views/SearchView.vue'),
          meta: { title: '关键词搜索' },
        },
        {
          path: 'library',
          name: 'library',
          component: () => import('@/views/LibraryView.vue'),
          meta: { title: '片库浏览' },
        },
        {
          path: 'column',
          name: 'column',
          component: () => import('@/views/ColumnView.vue'),
          meta: { title: '栏目页' },
        },
        {
          path: 'ting',
          name: 'ting',
          component: () => import('@/views/TingView.vue'),
          meta: { title: '听音' },
        },
        {
          path: 'fourk',
          name: 'fourk',
          component: () => import('@/views/FourkView.vue'),
          meta: { title: '4K专区' },
        },
        {
          path: 'settings',
          name: 'settings',
          component: () => import('@/views/SettingsView.vue'),
          meta: { title: '设置' },
        },
      ],
    },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
});

export default router;
