# OPCS-4 للغة Rust

حلّل رموز الإجراءات في المملكة المتحدة وصنّفها وتحقّق منها باستخدام حزمة Rust خالية من التبعيات.

يُعدّ OPCS-4، أي تصنيف OPCS للتدخلات والإجراءات، معيارَ الترميز السريري في المملكة المتحدة، ويُستخدم في جميع أنحاء هيئة الخدمات الصحية الوطنية (NHS) لتسجيل العمليات والإجراءات والتدخلات لأغراض تقارير المستشفيات وتخطيط الخدمات والتمويل. تحلّل حزمة `opcs` رموز OPCS-4 وتتحقّق من صحتها، وتضعها في فصولها، وتفحص تسلسلات الرموز وفق المعايير الوطنية للترميز السريري.

## شيفرة فقط

لا يتضمن هذا المشروع أي محتوى من تصنيف OPCS-4. تنشر NHS England القائمة الجدولية (Tabular List) وعناوين الرموز: نزّل إصدارًا من TRUD وفق شروطه الخاصة، وحمّله باستخدام `Classification::from_reader`.

## الميزات

- **الرموز:** تحليل `H22.9` و`H229` والفئات مثل `H22` مع أخطاء محددة النوع، وتمييز `.8` (محدد آخر) و`.9` (غير محدد).
- **الفصول:** جميع الفصول الأربعة والعشرين، ونطاقاتها المنشورة، والفصل الذي تتبعه كل فئة تجاوز `O`. انظر [الفصول](الفصول/).
- **فحوص التسلسل:** فحص رموز الحلقة العلاجية وفق القواعد أدناه، مع إحالة كل نتيجة إلى معيارها.
- **المعايير:** جميع المعرّفات الـ171 في فهرس المعايير ضمن المعايير الوطنية للترميز السريري OPCS-4 (2026).
- **محمّل الإصدارات:** تحميل عناوين الرموز من ملف إصدار OPCS-4 الخاص بك.
- **آمن بالتصميم:** بلا تبعيات، وبلا شيفرة `unsafe`، ولا توقف مفاجئ (panic) مع أي مدخلات.

## فحوص التسلسل

| المعيار | الفحص |
|---|---|
| `PRule 7` | لا تُرمَّز رموز الفصلين Y وZ إلا في موضع ثانوي. |
| `PGCS14` | للإجراء نفسه، يجب أن يسبق رمز الفصل Y رمز الفصل Z. تُصدر الأداة تحذيرًا إذا جاء Y بعد Z في المجموعة نفسها. تبدأ رموز أخذ الطعوم والخزعات تسلسلًا جديدًا من Y إلى Z. |
| `PGCS16` | لا يأتي رمز “conversion from” (`.0`) أولًا أبدًا. |
| `PRule 5` | لا يجوز استخدام ‎.8 أو ‎.9 إلا في الفئة الرئيسية. |
| `PRule 6` | يجب عدم استخدام الرموز والفئات الملغاة. |
| `Appendix 1` | يُنبَّه إلى إجراءات الشبكة الموقوفة لتأكيدها مع الاستشاري المسؤول. |
| `PCSZ2` | لا يُضاف رمز الجانبية Z94 إلى إجراءات الفصل K (القلب). |

## بداية سريعة

يستخدم الإصدار 0.6.2 تصنيف OPCS-4.11. ويستخدم الإصدار 0.1.0 تصنيف OPCS-4.10.

```sh
cargo add opcs
```

```rust
use opcs::{check_sequence_str, Chapter, Code, Rule};

// O29 فئة تجاوز تابعة للفصل W.
let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W));

// يجب ألا يأتي رمز الجانبية أولًا أبدًا (PRule 7).
let findings = check_sequence_str(&["Z94.2", "M10.4"]).map_err(|(_, e)| e)?;
assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition);
```

## تثبيت أداة سطر الأوامر

ثبّت الأمر `opcs` باستخدام مدير حزم، أو نزّله من [صفحة الإصدارات](https://github.com/opcs-rust/opcs-rust/releases).

```sh
brew install opcs-rust/tap/opcs   # macOS و Linux
winget install opcs               # Windows
choco install opcs                # Windows
cargo install opcs-cli            # أي منصة، مع Rust
```

على Debian أو Ubuntu (‏amd64 وarm64)، ثبّت من [مستودع apt](https://github.com/opcs-rust/apt):

```sh
(
  set -e
  key=$(mktemp)
  trap 'rm -f "$key"' EXIT
  curl -fsSL https://opcs-rust.github.io/apt/opcs-archive-keyring.gpg -o "$key"
  echo "1aca580c99dd89b45fde9fb3adbd85852506b1c8d70f0cb80db3a5a684e9eca3  $key" | sha256sum -c -
  sudo install -m 0644 "$key" /usr/share/keyrings/opcs-archive-keyring.gpg
  echo "deb [signed-by=/usr/share/keyrings/opcs-archive-keyring.gpg] https://opcs-rust.github.io/apt stable main" |
    sudo tee /etc/apt/sources.list.d/opcs.list
  sudo apt update
  sudo apt install opcs
)
```

حزمة winget [في انتظار مراجعة Microsoft](https://github.com/microsoft/winget-pkgs/pull/515228). إلى أن تُقبل، استخدم Chocolatey أو أرشيف Windows من صفحة الإصدارات.

## البيانات الوهمية وسطر الأوامر

تعيد حزمة `opcs` تصدير منطقها من `opcs-core`. تضيف الميزة `fake` نوبات علاج مُصطنعة للاختبارات والعروض التوضيحية؛ وقد لا تكون رموزها موجودة في أي إصدار. أما الأمر `opcs` فيأتي من `opcs-cli`.

```sh
cargo add opcs --features fake
opcs fake --count 3 --seed 42
```

## لمعرفة المزيد

- [الشيفرة المصدرية على GitHub](https://github.com/opcs-rust/opcs-rust)
- [مواصفات المشروع](https://github.com/opcs-rust/opcs-rust/blob/main/spec/README.md)
- [المعايير الوطنية للترميز السريري OPCS-4 (2026)، NHS England (PDF، بالإنجليزية)](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf)
