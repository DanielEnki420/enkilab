import { defineConfig } from 'astro/config';

export default defineConfig({ site: 'https://enkilab.eu', output: 'static', build: { inlineStylesheets: 'always' }, devToolbar: { enabled: false } });
