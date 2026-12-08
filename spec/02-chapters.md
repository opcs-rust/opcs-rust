# 02 — Chapters and overflow categories

Source: NCCS OPCS-4 (2025), PRule 3 "Axis of the classification", PRule 5
"Capacity, overflow categories and principal and extended categories", and
the chapter headings.

1. There are 24 chapters: 20 body-system chapters (A–T and V–W), Chapter U
   (diagnostic imaging, testing and rehabilitation), Chapter X
   (miscellaneous operations), and two subsidiary chapters, Y (methods of
   operation) and Z (sites and laterality of operation).
2. The ranges published under each chapter heading:

   | Chapter | Title | Ranges |
   |---|---|---|
   | A | Nervous System | A01–A84 |
   | B | Endocrine System and Breast | B01–B45 |
   | C | Eye | C01–C91 |
   | D | Ear | D01–D28 |
   | E | Respiratory Tract | E01–E98 |
   | F | Mouth | *(no heading in NCCS 2025: no standards for F)* |
   | G | Upper Digestive Tract | G01–G82 |
   | H | Lower Digestive Tract | H01–H73 |
   | J | Other Abdominal Organs – Principally Digestive | J01–J77 |
   | K | Heart | K01–K78 |
   | L | Arteries and Veins | L01–L99, O01–O05, O15, O20 |
   | M | Urinary | M01–M86 |
   | N | Male Genital Organs | N01–N35 |
   | P | Lower Female Genital Tract | P01–P32 |
   | Q | Upper Female Genital Tract | Q01–Q58 |
   | R | Female Genital Tract Associated with Pregnancy, Childbirth and Puerperium | R01–R43 |
   | S | Skin | S01–S70 |
   | T | Soft Tissue | T01–T98 |
   | U | Diagnostic Imaging, Testing and Rehabilitation | U01–U54 |
   | V | Bones and Joints of Skull and Spine | V01–V70 |
   | W | Other Bones and Joints | W01–W99, O06–O10, O17–O19, O21–O27, O29, O32, O35, O37–O41, O49, O51 |
   | X | Miscellaneous Operations | X01–X98 |
   | Y | Subsidiary Classification of Methods of Operation | Y01–Y99, O44, O48 |
   | Z | Subsidiary Classification of Sites of Operation | Z01–Z99, O11–O14, O16, O28, O30–O31, O33–O34, O36, O42–O43, O45–O47, O50, O52–O53 |

   These ranges are informative for OPCS-4.10; membership of an actual code
   is decided by a loaded release (spec/05).
3. A non-`O` category belongs to the chapter of its letter. An overflow
   category `Onn` belongs to whichever of L, W, Y, Z lists it above; each of
   O01–O53 has exactly one owner. An `O` number no chapter lists has no
   known chapter (`None`), never a guessed one.
4. Principal/extended category pairs (e.g. E02 extended at E07) and the
   rule that only the principal category's `.8`/`.9` may be used are
   carried by Tabular List notes, which release files do not contain. Not
   implemented; a check would need that mapping as input.

Implemented in `opcs/src/chapter.rs`.
