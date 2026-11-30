// Projektseite (SPEC 14.5): Astro Starlight, Englisch unter /, Deutsch unter /de/.
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const repo = 'https://github.com/ckroeger/rusty-pomodoro-overlay';

export default defineConfig({
	site: 'https://ckroeger.github.io',
	base: '/rusty-pomodoro-overlay',
	integrations: [
		starlight({
			title: 'Rusty Pomodoro Overlay',
			logo: { src: '../assets/app-icon-256.png' },
			favicon: '/favicon.png',
			defaultLocale: 'root',
			locales: {
				root: { label: 'English', lang: 'en' },
				de: { label: 'Deutsch', lang: 'de' },
			},
			social: [{ icon: 'github', label: 'GitHub', href: repo }],
			customCss: ['./src/styles/tomate.css'],
			sidebar: [
				{ slug: 'installation' },
				{ slug: 'usage' },
				{ slug: 'settings' },
				{
					label: 'Themes',
					translations: { de: 'Themes' },
					items: [{ slug: 'themes/tutorial' }, { slug: 'themes/reference' }],
				},
			],
		}),
	],
});
