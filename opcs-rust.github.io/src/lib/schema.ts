// Schema.org JSON-LD entity and FAQ structured data for search engines and
// machine-readable verification of official project facts.

import { chapters, type Chapter } from '#lib/chapters.js';
import { WORKSPACE_MSRV, WORKSPACE_VERSION } from '#lib/crates.js';
import { DEFAULT_LOCALE, LOCALES, bcp47, ui } from '#lib/i18n.js';
import { SITE_ORIGIN, canonicalUrl } from '#lib/seo.js';

const REPO_URL = 'https://github.com/opcs-rust/opcs-rust';

type FaqItem = {
	question: string;
	answer: string;
};

type LocalizedCopy = {
	description: string;
	faq: FaqItem[];
};

const COPY: Record<string, LocalizedCopy> = {
	en: {
		description:
			'A zero-dependency Rust workspace for OPCS-4 (OPCS-4.11), the UK classification of interventions and procedures: code parsing, chapters and overflow O categories, NCCS OPCS-4 (2026) sequencing checks, the 171-entry Index of Standards, and a release-file loader.',
		faq: [
			{
				question: 'What do the opcs crate and opcs-cli binary provide?',
				answer:
					'They implement the structural rules of OPCS-4.11 from the National Clinical Coding Standards OPCS-4 (2026) v13.1: code and category parsing (H22.9, H229, H22), all 24 chapters and overflow O categories, episode sequencing checks, the 171-entry Index of Standards, and a tab-separated release-file loader.'
			},
			{
				question: 'Does opcs-rust include NHS OPCS-4 classification content?',
				answer:
					'No. opcs-rust is an independent, code-only project not affiliated with, endorsed by, or certified by NHS England. It ships no OPCS-4 Tabular List or Alphabetical Index. Obtain releases from NHS England TRUD under their own terms and load them at run time with Classification::from_reader.'
			},
			{
				question: 'How do overflow O categories work in OPCS-4?',
				answer:
					'O is the overflow letter (PRule 5), not a separate chapter. Each Onn category belongs to Chapter L, W, Y, or Z depending on its number. Always use Code::chapter() rather than the first letter to determine a code’s chapter.'
			},
			{
				question: 'Which NCCS rules does check_sequence cover?',
				answer:
					'The checks cover PRule 7 (Chapter Y and Z codes only in secondary positions), PGCS14 (warning when Y follows Z in a group, except when a harvest or biopsy code starts a new sequence), PGCS16 (a “conversion from” code never comes first), PRule 5 (only the principal category may use .8 or .9), PRule 6 (retired codes and categories), Appendix 1 (paused mesh procedures as warnings), and PCSZ2 (no Z94 laterality with Chapter K heart procedures).'
			},
			{
				question: 'What are the dependency, safety, and licensing guarantees?',
				answer:
					`The four published crates (opcs, opcs-core, opcs-cli and opcs-fake) have zero external dependencies (including dev-dependencies), forbid unsafe code (#![forbid(unsafe_code)]), use checked arithmetic, and never panic on any input their types allow. Code is licensed under your choice of MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 (MSRV ${WORKSPACE_MSRV}).`
			}
		]
	},
	zh: {
		description:
			'零外部依赖的 OPCS-4（OPCS-4.11）Rust 工作区，覆盖英国介入与手术操作分类的代码解析、24 个章节与溢出 O 类目、NCCS OPCS-4 (2026) 顺序检查、171 条标准索引以及发布文件加载器。',
		faq: [
			{
				question: 'opcs crate 和 opcs-cli 命令行工具提供哪些功能？',
				answer:
					'两者实现了《国家临床编码标准 OPCS-4 (2026)》v13.1 中 OPCS-4.11 的结构规则：代码与类目解析（H22.9、H229、H22）、全部 24 个章节与溢出 O 类目、编码序列检查、171 条标准索引，以及制表符分隔发布文件加载器。'
			},
			{
				question: 'opcs-rust 是否包含 NHS OPCS-4 分类内容？',
				answer:
					'不包含。opcs-rust 是仅含代码的独立项目，与 NHS England 无关联，亦未获其认可或认证，不包含 OPCS-4 表列清单或字母索引。请按 NHS England TRUD 的条款获取发布文件，并在运行时通过 Classification::from_reader 加载。'
			},
			{
				question: 'OPCS-4 中的溢出 O 类目如何归属章节？',
				answer:
					'O 是溢出字母（PRule 5），并非独立章节。每个 Onn 类目按编号归属于 L、W、Y 或 Z 章。判断章节时请始终使用 Code::chapter()，而不要只看首字母。'
			},
			{
				question: 'check_sequence 检查哪些 NCCS 顺序规则？',
				answer:
					'check_sequence 检查 PRule 7（Y、Z 章代码只能位于次要位置）、PGCS14（同一组中 Y 排在 Z 之后时发出警告，组织采集或活检编码开启新序列时除外）、PGCS16（“conversion from”代码不得位于首位）、PRule 5（仅主类目可使用 .8 或 .9）、PRule 6（已停用代码与类目）、Appendix 1（暂停的网片手术警告）以及 PCSZ2（K 章心脏手术不得附加 Z94 侧别代码）。'
			},
			{
				question: '该项目有哪些依赖、安全与许可证保证？',
				answer:
					`已发布的四个 crate（opcs、opcs-core、opcs-cli、opcs-fake）具有零外部依赖（含开发依赖），禁止不安全代码（#![forbid(unsafe_code)]），使用受检算术，且对任意合法输入均不会 panic。代码采用七选一许可证：MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0（MSRV ${WORKSPACE_MSRV}）。`
			}
		]
	},
	hi: {
		description:
			'OPCS-4 (OPCS-4.11) के लिए शून्य बाहरी निर्भरता वाला Rust वर्कस्पेस: कोड पार्सिंग, 24 अध्याय और ओवरफ़्लो O श्रेणियाँ, NCCS OPCS-4 (2026) अनुक्रमण जाँच, 171 मानकों की सूची और रिलीज़-फ़ाइल लोडर।',
		faq: [
			{
				question: 'opcs क्रेट और opcs-cli टूल क्या प्रदान करते हैं?',
				answer:
					'ये National Clinical Coding Standards OPCS-4 (2026) v13.1 से OPCS-4.11 के संरचनात्मक नियम लागू करते हैं: कोड और श्रेणी पार्सिंग (H22.9, H229, H22), सभी 24 अध्याय और ओवरफ़्लो O श्रेणियाँ, अनुक्रमण जाँच, 171-प्रविष्टि मानक सूचकांक और टैब-पृथक रिलीज़-फ़ाइल लोडर।'
			},
			{
				question: 'क्या opcs-rust में NHS OPCS-4 वर्गीकरण सामग्री शामिल है?',
				answer:
					'नहीं। opcs-rust केवल कोड वाला एक स्वतंत्र प्रोजेक्ट है; यह NHS England से संबद्ध, समर्थित या प्रमाणित नहीं है और इसमें OPCS-4 Tabular List या Alphabetical Index नहीं है। NHS England TRUD से रिलीज़ प्राप्त करके Classification::from_reader से लोड करें।'
			},
			{
				question: 'OPCS-4 में ओवरफ़्लो O श्रेणियाँ कैसे काम करती हैं?',
				answer:
					'O एक ओवरफ़्लो अक्षर है (PRule 5), अलग अध्याय नहीं। प्रत्येक Onn श्रेणी अपनी संख्या के अनुसार अध्याय L, W, Y या Z से संबंधित होती है। अध्याय तय करने के लिए पहले अक्षर के बजाय हमेशा Code::chapter() का उपयोग करें।'
			},
			{
				question: 'check_sequence कौन-से NCCS अनुक्रमण नियम जाँचता है?',
				answer:
					'check_sequence PRule 7 (अध्याय Y और Z केवल द्वितीयक स्थिति में), PGCS14 (एक ही समूह में Z के बाद Y आने पर चेतावनी, सिवाय इसके कि ऊतक-संग्रह या बायोप्सी के कोड से नया क्रम शुरू हो), PGCS16 (“conversion from” कोड कभी पहले नहीं), PRule 5 (केवल मुख्य श्रेणी में .8 या .9), PRule 6 (सेवानिवृत्त कोड व श्रेणियाँ), Appendix 1 (स्थगित मेश प्रक्रियाओं की चेतावनी) और PCSZ2 (अध्याय K हृदय प्रक्रियाओं के साथ Z94 पार्श्वता नहीं) की जाँच करता है।'
			},
			{
				question: 'निर्भरता, सुरक्षा और लाइसेंस गारंटियाँ क्या हैं?',
				answer:
					`प्रकाशित चारों क्रेट (opcs, opcs-core, opcs-cli, opcs-fake) में शून्य बाहरी निर्भरताएँ हैं (dev-dependencies सहित), असुरक्षित कोड निषिद्ध है (#![forbid(unsafe_code)]), जाँचा गया अंकगणित उपयोग होता है और किसी भी इनपुट पर panic नहीं होता। कोड लाइसेंस: MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 (MSRV ${WORKSPACE_MSRV})।`
			}
		]
	},
	cy: {
		description:
			'Gweithle Rust di-ddibyniaeth ar gyfer OPCS-4 (OPCS-4.11), dosbarthiad ymyriadau a gweithdrefnau’r DU: dosrannu codau, 24 pennod a chategorïau gorlif O, gwiriadau dilyniant NCCS OPCS-4 (2026), mynegai o 171 safon, a llwythwr ffeil ryddhau.',
		faq: [
			{
				question: 'Beth mae’r crât opcs ac offeryn opcs-cli yn ei ddarparu?',
				answer:
					'Maent yn gweithredu rheolau strwythurol OPCS-4.11 o National Clinical Coding Standards OPCS-4 (2026) v13.1: dosrannu codau a chategorïau (H22.9, H229, H22), pob un o’r 24 pennod a chategorïau gorlif O, gwiriadau dilyniant, mynegai 171 safon, a llwythwr ffeil ryddhau wedi’i gwahanu gan dabiau.'
			},
			{
				question: 'A yw opcs-rust yn cynnwys cynnwys dosbarthiad NHS OPCS-4?',
				answer:
					'Nac ydy. Prosiect annibynnol cod-yn-unig yw opcs-rust; nid yw’n gysylltiedig ag NHS England nac wedi’i gymeradwyo na’i ardystio ganddo, ac nid yw’n cynnwys y Tabular List nac ychwaith yr Alphabetical Index. Lawrlwythwch ryddhad o NHS England TRUD a’i lwytho gyda Classification::from_reader.'
			},
			{
				question: 'Sut mae categorïau gorlif O yn gweithio yn OPCS-4?',
				answer:
					'Llythyren orlif yw O (PRule 5), nid pennod ar wahân. Mae pob categori Onn yn perthyn i Bennod L, W, Y neu Z yn ôl ei rif. Defnyddiwch Code::chapter() bob amser yn lle’r llythyren gyntaf i ganfod y bennod.'
			},
			{
				question: 'Pa reolau dilyniant NCCS mae check_sequence yn eu gwirio?',
				answer:
					'Mae check_sequence yn gwirio PRule 7 (codau Penodau Y a Z mewn safle eilaidd yn unig), PGCS14 (rhybudd pan fydd Y yn dilyn Z mewn grŵp, ac eithrio pan fydd cod cynaeafu meinwe neu fiopsi yn dechrau dilyniant newydd), PGCS16 (cod “conversion from” byth yn gyntaf), PRule 5 (y prif gategori yn unig sy’n cael defnyddio .8 neu .9), PRule 6 (codau a chategorïau wedi’u hymddeol), Appendix 1 (rhybuddion am weithdrefnau rhwyll wedi’u hoedi), a PCSZ2 (dim ochr-benodi Z94 gyda gweithdrefnau calon Pennod K).'
			},
			{
				question: 'Beth yw’r gwarantau dibyniaeth, diogelwch a thrwyddedu?',
				answer:
					`Nid oes gan y pedwar crât cyhoeddedig (opcs, opcs-core, opcs-cli ac opcs-fake) unrhyw ddibyniaethau allanol (gan gynnwys dev-dependencies), maent yn gwahardd cod anniogel (#![forbid(unsafe_code)]), yn defnyddio rhifyddeg wedi’i gwirio, ac nid ydynt byth yn creu panic ar unrhyw fewnbwn. Trwydded cod: MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 (MSRV ${WORKSPACE_MSRV}).`
			}
		]
	},
	ar: {
		description:
			'مساحة عمل Rust بدون اعتماديات خارجية لتصنيف OPCS-4 (OPCS-4.11) البريطاني للتدخلات والإجراءات: تحليل الرموز، الفصول الـ 24 وفئات الفائض O، فحوص تسلسل NCCS OPCS-4 (2026)، فهرس المعايير المكون من 171 بندًا، ومحمّل ملف الإصدار.',
		faq: [
			{
				question: 'ماذا توفر حزمة opcs وأداة سطر الأوامر opcs-cli؟',
				answer:
					'تنفذ القواعد الهيكلية لتصنيف OPCS-4.11 وفق معايير الترميز السريري الوطنية NCCS OPCS-4 (2026) الإصدار v13.1: تحليل الرموز والفئات (H22.9 وH229 وH22)، جميع الفصول الـ 24 وفئات الفائض O، فحوص تسلسل الرموز، فهرس 171 معيارًا، ومحمّل ملفات الإصدار المفصولة بعلامات جدولة.'
			},
			{
				question: 'هل يتضمن مشروع opcs-rust محتوى تصنيف NHS OPCS-4؟',
				answer:
					'لا. المشروع مستقل ويضم شيفرة برمجية فقط، ولا يرتبط بـ NHS England ولا تعتمده ولا تصادق عليه، ولا يتضمن القائمة الجدولية أو الفهرس الأبجدي. احصل على الإصدار من NHS England TRUD وحمّله أثناء التشغيل باستخدام Classification::from_reader.'
			},
			{
				question: 'كيف تعمل فئات الفائض O في OPCS-4؟',
				answer:
					'الحرف O هو حرف فائض (PRule 5) وليس فصلًا مستقلًا. تنتمي كل فئة Onn إلى الفصل L أو W أو Y أو Z حسب رقمها. استخدم دائمًا Code::chapter() بدلًا من الحرف الأول لتحديد الفصل.'
			},
			{
				question: 'ما قواعد التسلسل التي يتحقق منها check_sequence؟',
				answer:
					'يتحقق check_sequence من PRule 7 (رموز الفصلين Y وZ في الموضع الثانوي فقط)، وPGCS14 (تحذير إذا جاء Y بعد Z في المجموعة نفسها، إلا إذا بدأ رمز أخذ طُعم أو خزعة تسلسلًا جديدًا)، وPGCS16 (رمز “conversion from” لا يأتي أولًا)، وPRule 5 (الفئة الرئيسية فقط يمكنها استخدام .8 أو .9)، وPRule 6 (الرموز والفئات المتوقفة)، وAppendix 1 (تحذيرات الإجراءات الشبكية المعلّقة)، وPCSZ2 (منع استخدام رمز الجانب Z94 مع إجراءات القلب في الفصل K).'
			},
			{
				question: 'ما ضمانات الاعتماديات والأمان والترخيص؟',
				answer:
					`لا تحتوي الحزم الأربع المنشورة (opcs وopcs-core وopcs-cli وopcs-fake) على أي اعتماديات خارجية (بما في ذلك اعتماديات التطوير)، وتمنع الشيفرة غير الآمنة (#![forbid(unsafe_code)])، وتستخدم حسابًا متحققًا منه دون panic على أي إدخال. ترخيص الشيفرة: MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 (MSRV ${WORKSPACE_MSRV}).`
			}
		]
	}
};

const copyFor = (locale?: string): LocalizedCopy => {
	const lang = (locale ?? DEFAULT_LOCALE).split('-')[0];
	return COPY[lang] ?? COPY.en;
};

/** Wrap a JSON-LD object in a safe `<script type="application/ld+json">` tag. */
export function jsonLdScript(data: Record<string, unknown>): string {
	return `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;
}

/** Entity + FAQPage Schema.org JSON-LD for the canonical and localized home pages. */
export function homeJsonLd(locale?: string): Record<string, unknown> {
	const copy = copyFor(locale);
	const pagePath = locale ? `/locales/${locale}/` : '/';
	const t = ui(locale);
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'SoftwareSourceCode',
				'@id': `${SITE_ORIGIN}/#software`,
				name: 'opcs',
				alternateName: ['opcs-rust', 'opcs-cli'],
				description: copy.description,
				version: WORKSPACE_VERSION,
				codeRepository: REPO_URL,
				url: `${SITE_ORIGIN}/`,
				programmingLanguage: {
					'@type': 'ComputerLanguage',
					name: 'Rust',
					url: 'https://www.rust-lang.org/'
				},
				runtimePlatform: `Rust (MSRV ${WORKSPACE_MSRV})`,
				license: 'https://spdx.org/licenses/MIT.html',
				keywords: ['OPCS-4', 'OPCS-4.11', 'NHS', 'clinical coding', 'NCCS', 'Rust'],
				author: {
					'@type': 'Person',
					name: 'Joel Parker Henderson',
					url: 'https://github.com/joelparkerhenderson'
				},
				inLanguage: bcp47(locale ?? DEFAULT_LOCALE)
			},
			{
				'@type': 'WebSite',
				'@id': `${SITE_ORIGIN}/#website`,
				url: `${SITE_ORIGIN}/`,
				name: `opcs — ${t.wordmark}`,
				license: 'https://www.apache.org/licenses/LICENSE-2.0',
				inLanguage: LOCALES.map(bcp47)
			},
			{
				'@type': 'FAQPage',
				'@id': `${canonicalUrl(pagePath)}#faq`,
				inLanguage: bcp47(locale ?? DEFAULT_LOCALE),
				mainEntity: copy.faq.map((item) => ({
					'@type': 'Question',
					name: item.question,
					acceptedAnswer: {
						'@type': 'Answer',
						text: item.answer
					}
				}))
			}
		]
	};
}

const unescapeHtml = (s: string): string =>
	s.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');

/** The chapter table of a rendered chapters topic, so JSON-LD matches the visible text. */
export function chapterRows(html: string): Chapter[] {
	const row = /<tr><th scope="row"><code>([A-Z])<\/code><\/th><td>(.*?)<\/td><td>(.*?)<\/td><\/tr>/g;
	return [...html.matchAll(row)].map(([, letter, title, ranges]) => ({
		letter,
		title: unescapeHtml(title),
		ranges: unescapeHtml(ranges)
	}));
}

/** WebPage + BreadcrumbList + ItemList Schema.org JSON-LD for chapters pages. */
export function chaptersJsonLd(options: {
	locale?: string;
	path: string;
	title: string;
	homeHref: string;
	rows?: Chapter[];
}): Record<string, unknown> {
	const list = options.rows?.length ? options.rows : chapters;
	const t = ui(options.locale);
	const pageUrl = canonicalUrl(options.path);
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'WebPage',
				'@id': `${pageUrl}#webpage`,
				url: pageUrl,
				name: options.title,
				inLanguage: bcp47(options.locale ?? DEFAULT_LOCALE),
				isPartOf: { '@id': `${SITE_ORIGIN}/#website` }
			},
			{
				'@type': 'BreadcrumbList',
				'@id': `${pageUrl}#breadcrumb`,
				itemListElement: [
					{
						'@type': 'ListItem',
						position: 1,
						name: t.home,
						item: canonicalUrl(options.homeHref)
					},
					{
						'@type': 'ListItem',
						position: 2,
						name: t.chapters,
						item: pageUrl
					}
				]
			},
			{
				'@type': 'ItemList',
				'@id': `${pageUrl}#chapters`,
				name: options.title,
				numberOfItems: list.length,
				itemListElement: list.map((ch, idx) => ({
					'@type': 'ListItem',
					position: idx + 1,
					name: `${ch.letter}: ${ch.title}`,
					description: ch.ranges
				}))
			}
		]
	};
}
