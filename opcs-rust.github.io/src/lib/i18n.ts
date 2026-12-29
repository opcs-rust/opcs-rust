// Locales, labels, and translated UI chrome, per
// spec/locales-for-global-sharing-with-svelte/index.md in the opcs-rust
// monorepo. Content (page text) lives in locales/<code>/; this file holds
// only the chrome around it.

/** The site's canonical locale: what `/` and `/chapters` show. */
export const DEFAULT_LOCALE = 'en-us';

/** Every locale, sorted by code, so each `-001` (World) variant sorts first in its language. */
export const LOCALES = [
	'ar-001',
	'ar-eg',
	'cy-001',
	'cy-gb',
	'en-001',
	'en-gb',
	'en-us',
	'hi-001',
	'hi-in',
	'zh-001',
	'zh-cn'
] as const;

export type Locale = (typeof LOCALES)[number];

export const isLocale = (code: string): code is Locale => (LOCALES as readonly string[]).includes(code);

/** The locale of a `/locales/<code>/...` path, if it has one. */
export function localeFromPath(path: string): Locale | undefined {
	const code = path.match(/^\/locales\/([^/]+)(?:\/|$)/)?.[1];
	return code && isLocale(code) ? code : undefined;
}

/**
 * Where to go when the locale picker reports `next`: this page in that locale
 * (`peers`, by .locale-peer-id), or the locale's home page when there is none.
 * The picker also reports its starting value on every page load. That is not a
 * choice, so there is nowhere to go.
 */
export function localeTarget(
	next: string,
	current: string,
	peers: Record<string, string>
): string | undefined {
	return next === current ? undefined : (peers[next] ?? `/locales/${next}/`);
}

/** Picker labels, each written in its own language. */
export const LOCALE_LABELS: Record<string, string> = {
	'ar-001': 'العربية (العالم)',
	'ar-eg': 'العربية (مصر)',
	'cy-001': 'Cymraeg (Y Byd)',
	'cy-gb': 'Cymraeg (Y Deyrnas Unedig)',
	'en-001': 'English (World)',
	'en-gb': 'English (United Kingdom)',
	'en-us': 'English (United States)',
	'hi-001': 'हिन्दी (विश्व)',
	'hi-in': 'हिन्दी (भारत)',
	'zh-001': '普通话（世界）',
	'zh-cn': '普通话（中国）'
};

/** A locale's label, falling back to the raw code. */
export const localeLabel = (code: string): string => LOCALE_LABELS[code] ?? code;

/** Language endonyms, from spec/locales-for-global-sharing-with-svelte/locales.tsv. */
const ENDONYMS: Record<string, string> = {
	ar: 'العربية',
	cy: 'Cymraeg',
	en: 'English',
	hi: 'हिन्दी',
	zh: '普通话'
};

/** The `-001` translations, by code, for the hero's "Translations:" sentence. */
export const translations = LOCALES.filter((l) => l.endsWith('-001')).map((locale) => ({
	locale,
	lang: bcp47(locale),
	name: ENDONYMS[locale.split('-')[0]] ?? locale
}));

/** `zh-cn` → `zh-CN`; `en-001` stays `en-001`. */
export function bcp47(code: string): string {
	const [lang, region] = code.split('-');
	return region ? `${lang}-${/^[a-z]{2}$/.test(region) ? region.toUpperCase() : region}` : lang;
}

export const dirOf = (code: string | undefined): 'rtl' | 'ltr' => (code?.startsWith('ar') ? 'rtl' : 'ltr');

export type Ui = {
	skipToContent: string;
	siteHeader: string;
	siteFooter: string;
	primaryNav: string;
	home: string;
	chapters: string;
	colorTheme: string;
	themeLabels: Record<'light' | 'dark', string>;
	sizeLabels: Record<'small' | 'medium' | 'large' | 'x-large', string>;
	textSize: string;
	language: string;
	sharePage: string;
	copyLink: string;
	linkCopied: string;
	copyFailed: string;
	license: string;
	builtWith: string;
	disclaimer: string;
	translations: string;
	viewOnGitHub: string;
	browseChapters: string;
	breadcrumb: string;
	wordmark: string;
	projectTags: string;
	notFound: string;
	notFoundText: string;
	/** Between items of an inline list: ', ' / '、' / '، '. */
	listSeparator: string;
};

const enUs: Ui = {
	skipToContent: 'Skip to content',
	siteHeader: 'Site header',
	siteFooter: 'Site footer',
	primaryNav: 'Primary',
	home: 'Home',
	chapters: 'Chapters',
	colorTheme: 'Color theme',
	themeLabels: { light: 'Light', dark: 'Dark' },
	sizeLabels: { small: 'Small', medium: 'Medium', large: 'Large', 'x-large': 'Extra large' },
	textSize: 'Text size',
	language: 'Language',
	sharePage: 'Share this page',
	copyLink: 'Copy link',
	linkCopied: 'Link copied',
	copyFailed: "Couldn't copy link",
	license: 'Code licensed',
	builtWith: 'Built with',
	disclaimer:
		'OPCS-4 is maintained by NHS England. This project is an independent work: it is not affiliated with, endorsed by, or certified by NHS England, and it ships no OPCS-4 classification content.',
	translations: 'Translations:',
	viewOnGitHub: 'View on GitHub',
	browseChapters: 'Browse the chapters',
	breadcrumb: 'Breadcrumb',
	wordmark: 'OPCS-4 for Rust',
	projectTags: 'Project tags',
	notFound: 'Page not found',
	notFoundText: 'This page does not exist, or it has moved.',
	listSeparator: ', '
};

const enGb: Ui = { ...enUs, colorTheme: 'Colour theme' };

const zh: Ui = {
	skipToContent: '跳到正文',
	siteHeader: '网站页眉',
	siteFooter: '网站页脚',
	primaryNav: '主导航',
	home: '首页',
	chapters: '章节',
	colorTheme: '颜色主题',
	themeLabels: { light: '浅色', dark: '深色' },
	sizeLabels: { small: '小', medium: '中', large: '大', 'x-large': '特大' },
	textSize: '文字大小',
	language: '语言',
	sharePage: '分享此页面',
	copyLink: '复制链接',
	linkCopied: '链接已复制',
	copyFailed: '无法复制链接',
	license: '代码许可证',
	builtWith: '构建工具',
	disclaimer:
		'OPCS-4 由 NHS England 维护。本项目为独立作品：与 NHS England 无关联，亦未获其认可或认证，且不包含任何 OPCS-4 分类内容。',
	translations: '译本：',
	viewOnGitHub: '在 GitHub 上查看',
	browseChapters: '浏览章节',
	breadcrumb: '面包屑导航',
	wordmark: '面向 Rust 的 OPCS-4',
	projectTags: '项目标签',
	notFound: '找不到页面',
	notFoundText: '此页面不存在或已移动。',
	listSeparator: '、'
};

const hi: Ui = {
	skipToContent: 'सामग्री पर जाएँ',
	siteHeader: 'साइट हेडर',
	siteFooter: 'साइट फ़ुटर',
	primaryNav: 'मुख्य नेविगेशन',
	home: 'मुखपृष्ठ',
	chapters: 'अध्याय',
	colorTheme: 'रंग थीम',
	themeLabels: { light: 'हल्की', dark: 'गहरी' },
	sizeLabels: { small: 'छोटा', medium: 'मध्यम', large: 'बड़ा', 'x-large': 'बहुत बड़ा' },
	textSize: 'पाठ का आकार',
	language: 'भाषा',
	sharePage: 'यह पृष्ठ साझा करें',
	copyLink: 'लिंक कॉपी करें',
	linkCopied: 'लिंक कॉपी हो गया',
	copyFailed: 'लिंक कॉपी नहीं हो सका',
	license: 'कोड लाइसेंस',
	builtWith: 'निर्मित',
	disclaimer:
		'OPCS-4 का रखरखाव NHS England करता है। यह परियोजना एक स्वतंत्र कार्य है: यह NHS England से संबद्ध, उसके द्वारा समर्थित या प्रमाणित नहीं है, और इसमें कोई OPCS-4 वर्गीकरण सामग्री शामिल नहीं है।',
	translations: 'अनुवाद:',
	viewOnGitHub: 'GitHub पर देखें',
	browseChapters: 'अध्याय देखें',
	breadcrumb: 'ब्रेडक्रंब',
	wordmark: 'Rust के लिए OPCS-4',
	projectTags: 'परियोजना टैग',
	notFound: 'पृष्ठ नहीं मिला',
	notFoundText: 'यह पृष्ठ मौजूद नहीं है या इसे स्थानांतरित कर दिया गया है।',
	listSeparator: ', '
};

const cy: Ui = {
	skipToContent: "Neidio i'r cynnwys",
	siteHeader: 'Pennyn y wefan',
	siteFooter: 'Troedyn y wefan',
	primaryNav: 'Prif lywio',
	home: 'Hafan',
	chapters: 'Penodau',
	colorTheme: 'Thema lliw',
	themeLabels: { light: 'Golau', dark: 'Tywyll' },
	sizeLabels: { small: 'Bach', medium: 'Canolig', large: 'Mawr', 'x-large': 'Mawr iawn' },
	textSize: 'Maint testun',
	language: 'Iaith',
	sharePage: "Rhannu'r dudalen hon",
	copyLink: "Copïo'r ddolen",
	linkCopied: "Dolen wedi'i chopïo",
	copyFailed: "Methu copïo'r ddolen",
	license: 'Trwydded y cod',
	builtWith: 'Adeiladwyd gyda',
	disclaimer:
		"NHS England sy'n cynnal OPCS-4. Gwaith annibynnol yw'r prosiect hwn: nid yw'n gysylltiedig ag NHS England, nac wedi'i gymeradwyo na'i ardystio ganddo, ac nid yw'n cynnwys unrhyw gynnwys dosbarthiad OPCS-4.",
	translations: 'Cyfieithiadau:',
	viewOnGitHub: 'Gweld ar GitHub',
	browseChapters: "Pori'r penodau",
	breadcrumb: 'Briwsion bara',
	wordmark: 'OPCS-4 ar gyfer Rust',
	projectTags: 'Tagiau prosiect',
	notFound: 'Heb ganfod y dudalen',
	notFoundText: "Nid yw'r dudalen hon yn bodoli, neu mae wedi symud.",
	listSeparator: ', '
};

const ar: Ui = {
	skipToContent: 'تخطَّ إلى المحتوى',
	siteHeader: 'رأس الموقع',
	siteFooter: 'تذييل الموقع',
	primaryNav: 'التنقل الرئيسي',
	home: 'الرئيسية',
	chapters: 'الفصول',
	colorTheme: 'سمة الألوان',
	themeLabels: { light: 'فاتح', dark: 'داكن' },
	sizeLabels: { small: 'صغير', medium: 'متوسط', large: 'كبير', 'x-large': 'كبير جدًا' },
	textSize: 'حجم النص',
	language: 'اللغة',
	sharePage: 'شارك هذه الصفحة',
	copyLink: 'انسخ الرابط',
	linkCopied: 'تم نسخ الرابط',
	copyFailed: 'تعذّر نسخ الرابط',
	license: 'ترخيص الشيفرة',
	builtWith: 'بُني باستخدام',
	disclaimer:
		'تتولى NHS England صيانة OPCS-4. هذا المشروع عمل مستقل: لا يرتبط بـ NHS England ولا تعتمده ولا تصادق عليه، ولا يتضمن أي محتوى من تصنيف OPCS-4.',
	translations: 'الترجمات:',
	viewOnGitHub: 'اعرضه على GitHub',
	browseChapters: 'تصفّح الفصول',
	breadcrumb: 'مسار التنقل',
	wordmark: 'OPCS-4 للغة Rust',
	projectTags: 'وسوم المشروع',
	notFound: 'الصفحة غير موجودة',
	notFoundText: 'هذه الصفحة غير موجودة أو نُقلت.',
	listSeparator: '، '
};

const UI: Record<Locale, Ui> = {
	'ar-001': ar,
	'ar-eg': ar,
	'cy-001': cy,
	'cy-gb': cy,
	'en-001': enGb,
	'en-gb': enGb,
	'en-us': enUs,
	'hi-001': hi,
	'hi-in': hi,
	'zh-001': zh,
	'zh-cn': zh
};

/** UI chrome for a locale; the canonical (en-us) chrome when none is given. */
export const ui = (locale?: string): Ui => (locale && isLocale(locale) ? UI[locale] : enUs);
