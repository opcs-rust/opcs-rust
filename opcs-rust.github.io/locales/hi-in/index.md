# Rust के लिए OPCS-4

एक शून्य-निर्भरता Rust crate के साथ यूके के प्रक्रिया कोडों को पार्स करें, उनका अध्याय पहचानें और उनकी जाँच करें।

OPCS-4, यानी OPCS हस्तक्षेपों और प्रक्रियाओं का वर्गीकरण, यूके का नैदानिक कोडिंग मानक है, जिसका उपयोग पूरे NHS में अस्पताल रिपोर्टिंग, सेवा नियोजन और वित्तपोषण के लिए ऑपरेशनों, प्रक्रियाओं और हस्तक्षेपों को दर्ज करने हेतु किया जाता है। `opcs` crate OPCS-4 कोडों को पार्स और सत्यापित करता है, उन्हें उनके अध्यायों में रखता है, और कोड किए गए अनुक्रमों को राष्ट्रीय नैदानिक कोडिंग मानकों के विरुद्ध जाँचता है।

## केवल कोड

यह परियोजना कोई OPCS-4 वर्गीकरण सामग्री शामिल नहीं करती। तालिका सूची (Tabular List) और कोड शीर्षक NHS England प्रकाशित करता है: उसकी अपनी शर्तों के अंतर्गत TRUD से कोई रिलीज़ डाउनलोड करें और उसे `Classification::from_reader` से लोड करें।

## विशेषताएँ

- **कोड:** `H22.9`, `H229` और `H22` जैसी श्रेणियों को टाइप की गई त्रुटियों के साथ पार्स करें; `.8` (अन्य निर्दिष्ट) और `.9` (अनिर्दिष्ट) पहचानें।
- **अध्याय:** सभी 24 अध्याय, उनकी प्रकाशित सीमाएँ, और वह अध्याय जिससे प्रत्येक ओवरफ़्लो `O` श्रेणी संबंधित है। देखें [अध्याय](अध्याय/)।
- **अनुक्रम जाँच:** किसी एपिसोड के कोडों को नीचे दिए नियमों के विरुद्ध जाँचें; हर निष्कर्ष अपने मानक का हवाला देता है।
- **मानक:** राष्ट्रीय नैदानिक कोडिंग मानक OPCS-4 (2026) की मानक-सूची के सभी 171 पहचानकर्ता।
- **रिलीज़ लोडर:** अपनी OPCS-4 रिलीज़ फ़ाइल से कोड शीर्षक लोड करें।
- **सुरक्षित डिज़ाइन:** कोई निर्भरता नहीं, कोई `unsafe` कोड नहीं, और किसी भी इनपुट पर panic नहीं।

## अनुक्रम जाँच

| मानक | जाँच |
|---|---|
| `PRule 7` | अध्याय Y और Z के कोड केवल द्वितीयक स्थान पर ही कोड किए जाते हैं। |
| `PGCS14` | एक ही प्रक्रिया के लिए Y का कोड Z के कोड से पहले आना चाहिए। एक ही समूह में Z के बाद Y आने पर चेतावनी मिलती है। ऊतक-संग्रह और बायोप्सी के कोड से नया Y–Z क्रम शुरू होता है। |
| `PGCS16` | “conversion from” कोड (`.0`) कभी पहले स्थान पर नहीं आता। |
| `PRule 5` | केवल मुख्य श्रेणी में .8 या .9 का उपयोग किया जा सकता है। |
| `PRule 6` | निरस्त कोडों और श्रेणियों का उपयोग नहीं किया जाना चाहिए। |
| `Appendix 1` | रोकी गई मेश प्रक्रियाओं को ज़िम्मेदार कंसल्टेंट से पुष्टि के लिए चिह्नित किया जाता है। |
| `PCSZ2` | अध्याय K (हृदय) की प्रक्रियाओं के साथ Z94 पार्श्वता कोड नहीं जोड़ा जाता। |

## त्वरित शुरुआत

संस्करण 0.6.2 में OPCS-4.11 का उपयोग होता है। संस्करण 0.1.0 में OPCS-4.10 का उपयोग होता है।

```sh
cargo add opcs
```

```rust
use opcs::{check_sequence_str, Chapter, Code, Rule};

// O29 अध्याय W की एक ओवरफ़्लो श्रेणी है।
let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W));

// पार्श्वता कोड कभी पहले नहीं आना चाहिए (PRule 7)।
let findings = check_sequence_str(&["Z94.2", "M10.4"]).map_err(|(_, e)| e)?;
assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition);
```

## कमांड लाइन इंस्टॉल करें

`opcs` कमांड को पैकेज मैनेजर से इंस्टॉल करें, या उसे [रिलीज़ पेज](https://github.com/opcs-rust/opcs-rust/releases) से डाउनलोड करें।

```sh
brew install opcs-rust/tap/opcs   # macOS और Linux
winget install opcs               # Windows
choco install opcs                # Windows
cargo install opcs-cli            # कोई भी प्लेटफ़ॉर्म, Rust के साथ
```

Debian या Ubuntu (amd64 और arm64) पर [apt रिपॉज़िटरी](https://github.com/opcs-rust/apt) से इंस्टॉल करें:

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

winget पैकेज [Microsoft की समीक्षा की प्रतीक्षा में है](https://github.com/microsoft/winget-pkgs/pull/515228)। स्वीकृत होने तक, Chocolatey या रिलीज़ पेज के Windows आर्काइव का उपयोग करें।

## नकली डेटा और कमांड लाइन

`opcs` crate अपना तर्क `opcs-core` से पुनः निर्यात करता है। `fake` फ़ीचर परीक्षण और प्रदर्शन के लिए कृत्रिम एपिसोड जोड़ता है; उनके कोड हो सकता है किसी भी रिलीज़ में मौजूद न हों। `opcs` कमांड `opcs-cli` से मिलता है।

```sh
cargo add opcs --features fake
opcs fake --count 3 --seed 42
```

## और जानें

- [GitHub पर स्रोत कोड](https://github.com/opcs-rust/opcs-rust)
- [परियोजना विनिर्देश](https://github.com/opcs-rust/opcs-rust/blob/main/spec/README.md)
- [राष्ट्रीय नैदानिक कोडिंग मानक OPCS-4 (2026), NHS England (PDF, अंग्रेज़ी में)](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf)
