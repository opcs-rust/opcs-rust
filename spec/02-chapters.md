# 02 — Chapters and overflow categories

Source: NCCS OPCS-4 (2026), PRule 3 "Axis of the classification", PRule 5
"Capacity, overflow categories and principal and extended categories", and
the chapter headings.

1. There are 24 chapters: 20 body-system chapters (A–T and V–W), Chapter U
   (diagnostic imaging, testing and rehabilitation), Chapter X
   (miscellaneous operations), and two subsidiary chapters, Y (methods of
   operation) and Z (sites and laterality of operation).
2. Use the NCCS chapter headings for ranges, except for three chapters whose
   ranges come from the OPCS-4.11 Tabular List.
   [F](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-2.html#F01) and
   [N](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-5.html#N01) have no
   heading in this edition. The heading for
   [J](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-4.html#J79) stops at
   J78, but the Tabular List has J79 and the NCCS text uses it.

   | Chapter | Title | Ranges |
   |---|---|---|
   | A | Nervous System | A01–A84 |
   | B | Endocrine System and Breast | B01–B45 |
   | C | Eye | C01–C92 |
   | D | Ear | D01–D28 |
   | E | Respiratory Tract | E01–E98 |
   | F | Mouth | F01–F67 |
   | G | Upper Digestive Tract | G01–G84 |
   | H | Lower Digestive Tract | H01–H74 |
   | J | Other Abdominal Organs – Principally Digestive | J01–J79 |
   | K | Heart | K01–K79 |
   | L | Arteries and Veins | L01–L99, O01–O05, O15, O20, O54, O56 |
   | M | Urinary | M01–M92 |
   | N | Male Genital Organs | N01–N35 |
   | P | Lower Female Genital Tract | P01–P33 |
   | Q | Upper Female Genital Tract | Q01–Q63 |
   | R | Female Genital Tract Associated with Pregnancy, Childbirth and Puerperium | R01–R44 |
   | S | Skin | S01–S70 |
   | T | Soft Tissue | T01–T98 |
   | U | Diagnostic Imaging, Testing and Rehabilitation | U01–U54 |
   | V | Bones and Joints of Skull and Spine | V01–V71 |
   | W | Other Bones and Joints | W01–W99, O06–O10, O17–O19, O21–O27, O29, O32, O35, O37–O41, O49, O51, O55 |
   | X | Miscellaneous Operations | X01–X98 |
   | Y | Subsidiary Classification of Methods of Operation | Y01–Y99, O44, O48 |
   | Z | Subsidiary Classification of Sites of Operation | Z01–Z99, O11–O14, O16, O28, O30–O31, O33–O34, O36, O42–O43, O45–O47, O50, O52–O53 |

   Every chapter has ranges, so `Chapter::published_ranges` always gives them.
   They are informative for OPCS-4.11; membership of an actual code
   is decided by a loaded release (spec/05).
3. A non-`O` category belongs to the chapter of its letter. An overflow
   category `Onn` belongs to whichever of L, W, Y, Z lists it above; each of
   O01–O56 has exactly one owner. An `O` number no chapter lists has no
   known chapter (`None`), never a guessed one.
4. Only the principal category may take a residual subdivision (PRule 5).
   For an extended category, `Category::principal` returns its principal.
   For all others it returns `None`. Use the reciprocal category notes in
   the nine parts of the [OPCS-4.11 Tabular List](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-1.html).
   Match each principal's extension reference to the reverse reference on
   the extended heading. Never infer pairs from adjacency or release titles.

   Each of the 131 pairs lists the principal first and the extension second.

   A02→A06, A10→A11, A38→A43, A48→A46, A52→A56, A57→A58, A62→A71, A70→A72, A84→A82

   B28→B41, B29→B43, B30→B45

   C22→C23, C45→C42, C46→C44, C51→C50, C64→C63, C86→C92

   D08→D09

   E02→E07, E03→E18, E09→E66, E14→E16, E35→E32, E48→E67, E50→E69

   F11→F19, F14→F15, F16→F21

   G14→G12, G15→G20, G43→G42, G44→G46

   H15→H32, H20→H38, H23→H39, H26→H37, H33→H45, H55→H61

   J02→J78, J10→J77, J11→J06, J48→J76

   K57→K62, K59→K79, K60→K73, K61→K74

   L71→L66, L74→O54, L76→L89, L94→L99, L97→O15

   M13→M87, M19→M24, M29→M89, M49→M48, M53→M57, M55→M54, M64→M60, M70→M71, M73→M74, M76→M78

   P21→P32, P23→P28, P24→P30, P26→P33

   Q13→Q21, Q20→Q33, Q54→Q57

   R04→R11, R30→R31

   S62→S63

   T52→T56, T67→T66, T68→T73, T74→T82, T75→T78

   U11→U35, U12→U37, U17→U42, U19→U34, U21→U36, U28→U40, U29→U38

   V01→V02, V05→V71, V22→V69, V23→V70, V24→V53, V25→V67, V26→V68, V33→V51, V39→V66

   W08→O29, W28→O49, W31→O55, W77→O27, W81→O35, W83→W89, W84→O19

   X32→X47, X33→X54, X65→X69

   Y01→Y19, Y11→Y10, Y13→Y17, Y20→Y23, Y53→Y68, Y69→Y83, Y71→Y72, Y73→O48, Y91→O44

   Z01→O46, Z12→O52, Z24→Z88, Z25→O36, Z27→O11, Z28→O30, Z30→O34, Z33→O43, Z34→O45, Z35→O28, Z36→Z95, Z37→Z96, Z38→Z97, Z42→O53, Z61→O14, Z86→O50, Z89→O31, Z90→O13, Z92→O16

Implemented in `opcs-core/src/chapter.rs` and `opcs-core/src/extended.rs`.
