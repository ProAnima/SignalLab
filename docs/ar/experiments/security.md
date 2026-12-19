---
title: فحوص أمان API
description: افحص واجهة API يُسمح لك باختبارها وقارنها بما ينبغي أن تفعله — الوصول حسب الدور، وما تكشفه الاستجابة، وحدود المعدل، وتزوير الطلبات من جهة الخادم، وترويسات الأمان — بعقد التجارب وثلاثة قوالب جاهزة.
---

# فحوص أمان API

يمكن للتجربة أن تفحص أمان واجهة API كما تفحص أي شيء آخر: ترسل الطلبات ثم تحكم على ما عاد. لا يبحث Signal Lab
عن الثغرات — فهو ليس ماسحًا. أنت تقول ما ينبغي أن تفعله الـ API ولمن، ويثبت التشغيل أنها تفعله، في كل مرة،
في المحرر أو في سطر الأوامر أو في CI.

::: warning
افحص فقط واجهات API التي تملكها أو يُسمح لك باختبارها. القوالب الجاهزة تشير إلى عنوان الاسترجاع؛ فغيّر
معاملاتها إلى بيئة الاختبار الخاصة بك، ولا تغيّرها أبدًا إلى مضيف غيرك.
:::

## ما الذي يلتقطه كل فحص {#map}

| للالتقاط | استخدم | OWASP API Security Top 10 (2023) |
| --- | --- | --- |
| مستخدم يصل إلى كائنات مستخدم آخر، أو وظيفة مخصصة لدور آخر | [[ui:exp.templateAccess]]، يُشغَّل بمصفوفة | API1 Broken Object Level Authorization, API5 Broken Function Level Authorization |
| استجابة تحمل حقولًا لا ينبغي أن تحملها، أو تردد حقولًا لا ينبغي للعميل تعيينها | [[ui:exp.node.assert_schema]] مع `"additionalProperties": false` | API3 Broken Object Property Level Authorization |
| لا حد لسرعة استدعاء العميل | [[ui:exp.templateRateLimit]] — حمل، ثم فحص 429 و`Retry-After` | API4 Unrestricted Resource Consumption |
| الخادم يجلب عنوان URL سُلّم إليه | [[ui:exp.templateSsrf]] — انتظار يجب ألا يسمع شيئًا | API7 Server Side Request Forgery |
| غياب HSTS أو nosniff أو CSP، وCORS يثق بأي مصدر مع بيانات الاعتماد، وملفات تعريف ارتباط بلا سماتها | [[ui:exp.node.assert_security]] | API8 Security Misconfiguration |

افتح القوالب تحت [[ui:exp.templates]]، أو شغّلها بالاسم:
`signallab run ssrf-canary`.

## الوصول حسب الدور {#access}

[[ui:exp.templateAccess]] يرسل الطلب نفسه ثلاث مرات في وقت واحد — بدور المسؤول، وبدور مستخدم عادي، وبلا بيانات
اعتماد — ويقارن كل حالة بما ينبغي أن يناله ذلك الدور. الرموز أسرار، `{{secret.ADMIN_TOKEN}}` و
`{{secret.USER_TOKEN}}`، فلا تظهر أبدًا في خطوة أو تقرير أو الفاحص ([البيانات والقوالب](data.md#secrets)).

| المعامل | ما هو | الافتراضي |
| --- | --- | --- |
| `api` | عنوان URL الأساسي للـ API | `http://127.0.0.1:8080` |
| `path` | مسار الطلب | `/users/1/orders` |
| `admin`، `user`، `guest` | الحالة التي ينبغي أن ينالها كل دور | `200`، `200`، `401` |

يفحص التشغيل الواحد مسارًا واحدًا. أما المصفوفة فتفحص مسارات كثيرة: صف لكل كائن أو وظيفة، مع الحالة التي ينبغي
أن ينالها كل دور. ينبغي أن يُرفض للمستخدم كائن مستخدم آخر (على مستوى الكائن)؛ وينبغي أن تُرفض وظيفة المسؤول
لكل من سواه (على مستوى الوظيفة).

```json
[
  { "path": "/users/1/orders", "admin": 200, "user": 200, "guest": 401 },
  { "path": "/users/2/orders", "admin": 200, "user": 403, "guest": 401 },
  { "path": "/admin/users",    "admin": 200, "user": 403, "guest": 401 }
]
```

```bash
SIGNALLAB_SECRET_ADMIN_TOKEN=… SIGNALLAB_SECRET_USER_TOKEN=… \
  signallab run access-matrix --param api=http://127.0.0.1:8080 \
  --matrix-file roles.json --junit junit.xml
```

كل صف تشغيل قائم بذاته، يُسمّى بقيمه في الملخص وفي تقرير JUnit. انظر
[مصفوفة من التشغيلات](../automation/cli.md#matrix).

## ما تكشفه الاستجابة {#schema}

عقدة [[ui:exp.node.assert_schema]] بعد طلب [[ui:exp.node.http]] تفحص JSON الاستجابة وفق مخطط لما ينبغي أن
تعيده الـ API. اكتب الحقول المسموح بها، و`"additionalProperties": false` على كل كائن:

```json
{
  "type": "object",
  "required": ["id", "name"],
  "additionalProperties": false,
  "properties": {
    "id": { "type": "integer" },
    "name": { "type": "string" },
    "owner": { "type": "object", "additionalProperties": false, "properties": { "id": { "type": "integer" } } }
  }
}
```

الاستجابة التي فيها `password_hash` أو `is_admin` تفشل، وتسمّي الأحكام كل حقل بمؤشر JSON الخاص به:
`/password_hash` و`/owner/email`. وللبحث عن mass assignment أرسل حقلًا لا ينبغي للعميل تعيينه —
`"is_admin": true` في متن طلب — وتحقق من أن الجواب لا يقبله. انظر [مخطط JSON](nodes.md#node-assert_schema).

## حدود المعدل {#rate-limit}

[[ui:exp.templateRateLimit]] يرسل دفعة تحت [الحمل](load.md) — 20 طلبًا في الثانية لمدة ثانية، 4 في وقت واحد —
إلى واجهة API محاكاة تسمح بخمسة، مع العتبة `error_rate > 0`: يجب أن تلقى الدفعة رفضًا. ثم يجب أن يُجاب طلب
إضافي بـ 429، مع `Retry-After` لا يقل عن ثانية.

وجّه `api` إلى خدمتك أنت واحذف المحاكي لفحص الحد الحقيقي؛ وارفع المعدل والمدة إلى أن ينبغي أن ينطبق الحد.
العتبات في الحمل هي التي تقرر هل تنجح الخطوة؛ انظر [اختبار الحمل](load.md#thresholds).

## تزوير الطلبات من جهة الخادم {#canary}

[[ui:exp.templateSsrf]] يطلب من واجهة API أن تجلب عنوان URL — `POST {{api}}/fetch` مع
`{"url": "{{canary}}/latest/meta-data/"}` — وعنوان URL هذا خدمة داخلية محاكاة على عنوان الاسترجاع، تقوم مقام
البيانات الوصفية لسحابة. وعقدة [[ui:exp.node.wait_http]] على العنوان نفسه لا تتوقع أي طلب: فإذا جلبت الـ API
العنوان يومًا، التقطت الانتظار الطلب وفشل التشغيل، مع ذكر الطريقة والمسار ومن أرسله.

| المعامل | ما هو | الافتراضي |
| --- | --- | --- |
| `api` | الـ API التي تتلقى عنوان URL | `http://127.0.0.1:8080` |
| `canary` | العنوان الذي يستمع عليه الانتظار والمحاكي | `http://127.0.0.1:18199` |

غيّر الطلب إلى ما تتلقى فيه الـ API عنوان URL — صورة رمزية تُنزَّل، أو webhook يُستدعى، أو مستند يُستورد.
ويلتقط الكناري نفسه استدعاءً مُحقَنًا: أعطِ النظام قيد الاختبار عنوان الكناري في أي موضع ينبغي ألا يستدعيه
أبدًا. انظر [الكناري](nodes.md#canary).

## ترويسات الأمان {#headers}

عقدة [[ui:exp.node.assert_security]] بعد طلب تحكم على HSTS وnosniff وCSP وCORS وسمات ملفات تعريف الارتباط،
ولكل قاعدة حكمها الخاص. ولتجربة CORS ضع مصدرًا غريبًا على الطلب الذي قبلها:

1. في عقدة [[ui:exp.node.http]] أضف الترويسة `Origin` بالقيمة `https://attacker.example`.
2. بعدها أضف [[ui:exp.node.assert_security]].
3. شغّل. الـ API التي تجيب ذلك المصدر بـ
   `Access-Control-Allow-Origin: https://attacker.example` و
   `Access-Control-Allow-Credentials: true` تفشل في القاعدة.

القاعدة التي لا تنطبق — HSTS على http العادي، وCORS بلا `Origin`، وملفات تعريف الارتباط حين لا يُعيَّن أي
منها — تُعدّ غير منطبقة ولا تُفشل الخطوة. انظر [ترويسات الأمان](nodes.md#node-assert_security).

## النتائج {#results}

كل فحص خطوة كسائر الخطوات: ينجح التشغيل به أو يفشل، ويعرضه الخط الزمني، ويحفظه تقرير التشغيل. وفحص المخطط
أو الأمان يحفظ أيضًا أحكامه — القاعدة والحالة والسبب والقيم التي قرأها — على خطوته، في التقرير وفي JSON
الأمر `signallab run --json`؛ ويسرد سطر الأوامر وتقرير JUnit سطرًا لكل حكم، وكذلك جواب [`run_experiment`](../automation/mcp.md#tools-experiments) للمساعد. وبعد التشغيل حدّد العقدة لترى
الأحكام تحت [[ui:exp.verdicts]].
