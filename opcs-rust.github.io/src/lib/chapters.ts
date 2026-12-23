// OPCS-4.11 ranges from the NCCS and Tabular List (spec/02 rule 2).
// Keep in sync with opcs-core/src/chapter.rs and each locale's chapters topic.

export type Chapter = { letter: string; title: string; ranges: string };

export const chapters: Chapter[] = [
	{ letter: 'A', title: 'Nervous System', ranges: 'A01–A84' },
	{ letter: 'B', title: 'Endocrine System and Breast', ranges: 'B01–B45' },
	{ letter: 'C', title: 'Eye', ranges: 'C01–C92' },
	{ letter: 'D', title: 'Ear', ranges: 'D01–D28' },
	{ letter: 'E', title: 'Respiratory Tract', ranges: 'E01–E98' },
	{ letter: 'F', title: 'Mouth', ranges: 'F01–F67' },
	{ letter: 'G', title: 'Upper Digestive Tract', ranges: 'G01–G84' },
	{ letter: 'H', title: 'Lower Digestive Tract', ranges: 'H01–H74' },
	{ letter: 'J', title: 'Other Abdominal Organs – Principally Digestive', ranges: 'J01–J79' },
	{ letter: 'K', title: 'Heart', ranges: 'K01–K79' },
	{ letter: 'L', title: 'Arteries and Veins', ranges: 'L01–L99, O01–O05, O15, O20, O54, O56' },
	{ letter: 'M', title: 'Urinary', ranges: 'M01–M92' },
	{ letter: 'N', title: 'Male Genital Organs', ranges: 'N01–N35' },
	{ letter: 'P', title: 'Lower Female Genital Tract', ranges: 'P01–P33' },
	{ letter: 'Q', title: 'Upper Female Genital Tract', ranges: 'Q01–Q63' },
	{ letter: 'R', title: 'Female Genital Tract Associated with Pregnancy, Childbirth and Puerperium', ranges: 'R01–R44' },
	{ letter: 'S', title: 'Skin', ranges: 'S01–S70' },
	{ letter: 'T', title: 'Soft Tissue', ranges: 'T01–T98' },
	{ letter: 'U', title: 'Diagnostic Imaging, Testing and Rehabilitation', ranges: 'U01–U54' },
	{ letter: 'V', title: 'Bones and Joints of Skull and Spine', ranges: 'V01–V71' },
	{ letter: 'W', title: 'Other Bones and Joints', ranges: 'W01–W99, O06–O10, O17–O19, O21–O27, O29, O32, O35, O37–O41, O49, O51, O55' },
	{ letter: 'X', title: 'Miscellaneous Operations', ranges: 'X01–X98' },
	{ letter: 'Y', title: 'Subsidiary Classification of Methods of Operation', ranges: 'Y01–Y99, O44, O48' },
	{ letter: 'Z', title: 'Subsidiary Classification of Sites of Operation', ranges: 'Z01–Z99, O11–O14, O16, O28, O30–O31, O33–O34, O36, O42–O43, O45–O47, O50, O52–O53' },
];
