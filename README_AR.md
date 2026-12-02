<div dir="rtl">

# ChronosDB

[![CI](https://github.com/Alqudimi/chronos-db/actions/workflows/ci.yml/badge.svg)](https://github.com/Alqudimi/chronos-db/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/Alqudimi/chronos-db/blob/main/LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![GitHub stars](https://img.shields.io/github/stars/Alqudimi/chronos-db?style=social)](https://github.com/Alqudimi/chronos-db/stargazers)
[![GitHub issues](https://img.shields.io/github/issues/Alqudimi/chronos-db)](https://github.com/Alqudimi/chronos-db/issues)

**محرك حالات بسفر زمني لوكلاء الذكاء الاصطناعي: لقطات وتفرّع وإعادة تشغيل حتمية**

Time-travel state engine for AI agents: snapshots, branching, deterministic replay

> بناء وصيانة [Abdulaziz Mohammed Alqudimi](https://github.com/Alqudimi) — Alqudimi Technology · abodx1234freey@gmail.com

---

## جدول المحتويات

- [نظرة عامة](#نظرة-عامة)
- [الميزات الرئيسية](#الميزات-الرئيسية)
- [كيف يعمل](#كيف-يعمل)
- [البدء السريع](#البدء-السريع)
  - [المتطلبات](#المتطلبات)
  - [التثبيت](#التثبيت)
  - [الاستخدام](#الاستخدام)
- [بنية المشروع](#بنية-المشروع)
- [التوثيق](#التوثيق)
- [المساهمة](#المساهمة)
- [الأمان](#الأمان)
- [الترخيص](#الترخيص)
- [الدعم](#الدعم)

## نظرة عامة

High-performance, framework-agnostic time-travel state engine for AI agents: snapshot full state, branch reasoning chains, and deterministically replay from any point — written in Rust.

**ChronosDB** أحد مشاريع مجموعة [Alqudimi](https://github.com/Alqudimi?tab=repositories) — ذكاء اصطناعي، معالجة لغة عربية، أدوات مطورين، وهندسة قائمة على الأدلة. هذا المستودع يخدم مجال **agent-infra** وهو من نوع **library**.

**التقنيات المستخدمة:** Rust

## الميزات الرئيسية

- لقطات: حفظ حالة الوكيل كاملة في أي خطوة
- تفرّع الحالة: تشعيب سلاسل الاستدلال كفروع Git
- إعادة تشغيل حتمية من أي لقطة بنتائج مطابقة
- نواة Rust عالية الأداء بواجهة محايدة للأطر
- خط CI مدمج

## كيف يعمل

Log-structured state engine: every mutation appends an immutable record; snapshots are cheap materialized points, branches reference divergent replay heads, and replay re-executes from a snapshot deterministically.

## البدء السريع

### المتطلبات

- أدوات Rust المستقرة (يُنصح بـrustup)
- كارجو (يأتي مع Rust)

### التثبيت

```bash
cargo build --release
```

### الاستخدام

```bash
cargo run --example demo
```

## بنية المشروع

| المسار | الغرض |
|---|---|
| `src/` | Engine core (snapshots, branches, replay) |
| `tests/` | Rust tests |
| `.github/workflows/ci.yml` | CI |

## التوثيق

| المستند | اللغة | الغرض |
|---|---|---|
| [README_AR.md](README_AR.md) | العربية | هذا الملف — الدليل العربي الشامل |
| [README.md](README.md) | English | Project overview in English |
| [docs/GUIDE_AR.md](docs/GUIDE_AR.md) | العربية | الدليل الكامل خطوة بخطوة |
| [docs/GUIDE.md](docs/GUIDE.md) | English | Complete step-by-step guide |
| [docs/FAQ.md](docs/FAQ.md) | عربي + English | الأسئلة الشائعة |
| [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | عربي + English | حل المشاكل الشائعة |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | English | تصميم النظام |
| [docs/SETUP.md](docs/SETUP.md) | English | التهيئة التفصيلية |
| [CONTRIBUTING.md](CONTRIBUTING.md) | English | دليل المساهمة |
| [SECURITY.md](SECURITY.md) | English | سياسة الأمان |

## المساهمة

المساهمات مرحب بها! اقرأ [CONTRIBUTING.md](CONTRIBUTING.md) لمعرفة سير العمل والمعايير. نُقدّر بشكل خاص مساهمات التوثيق بالعربية والإنجليزية معاً.

1. اعمل Fork للمستودع
2. أنشئ فرعاً (`git checkout -b feature/amazing`)
3. ارفع تغييراتك (`git commit -m "إضافة: ميزة رائعة"`)
4. ادفع الفرع (`git push origin feature/amazing`)
5. افتح Pull Request

## الأمان

وجدت مشكلة أمنية؟ اقرأ [SECURITY.md](SECURITY.md) — أبلغ عنها بشكل خاص فقط، وليس عبر المشاكل العامة.

## الترخيص

مرخص بموجب **رخصة MIT** — راجع [LICENSE](LICENSE) للنص الكامل.

```
MIT License — Copyright (c) 2026 Abdulaziz Mohammed Alqudimi
```

## الدعم

- 📖 راجع [التوثيق](#التوثيق) و[الأسئلة الشائعة](docs/FAQ.md) أولاً
- 🐛 [افتح مشكلة](../../issues/new/choose) للأخطاء أو طلبات الميزات
- 📧 راسل المشرف: abodx1234freey@gmail.com
- ⭐ امنح المستودع نجمة إذا ساعدك

---

**[⬆ العودة للأعلى](#readme)**

صُنع بـ ❤️ بواسطة [Abdulaziz Mohammed Alqudimi](https://github.com/Alqudimi) · [Alqudimi Technology](https://github.com/Alqudimi)

</div>
