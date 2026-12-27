# النشر والتحديث التلقائي

التطبيق مهيأ للنشر مفتوح المصدر على GitHub مع تحديث تلقائي موقّع عبر Tauri v2 Updater.

## المفاتيح

تم توليد زوج مفاتيح التوقيع عند إعداد هذا المستودع:

- **المفتاح الخاص:** `C:\Users\hassa\.tauri\ai-quota-router.key` — سري، لا يُرفع إلى المستودع أبداً.
- **المفتاح العام:** مثبت مسبقاً في `src-tauri/tauri.conf.json` (حقل `plugins.updater.pubkey`).

> إن فقدت المفتاح الخاص لن تتمكن من توقيع تحديثات مستقبلية — خذ نسخة احتياطية آمنة منه الآن.

## قبل أول إصدار

1. ~~عدّل `plugins.updater.endpoints`~~ — مضبوط مسبقاً على
   `https://github.com/arabicdev-open/AI-Router/releases/latest/download/latest.json`.
2. أضف أسرار المستودع (Settings → Secrets and variables → Actions):
   - `TAURI_SIGNING_PRIVATE_KEY`: محتوى ملف المفتاح الخاص كاملاً.
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: فارغ (المفتاح مولّد بدون كلمة مرور)؛
     أو كلمة المرور إن أعدت توليده بكلمة.
3. اربط المستودع المحلي بالـremote وادفع:

```bash
git remote add origin https://github.com/arabicdev-open/AI-Router.git
git branch -M main
git push -u origin main
```

## إصدار نسخة

```bash
# حدّث version في src-tauri/tauri.conf.json ثم:
git commit -am "release: 2.1.0"
git tag v2.1.0
git push origin main --tags
```

دفق العمل `.github/workflows/release-desktop.yml` يقوم بالباقي:
1. يشغّل اختبارات Rust (cargo test).
2. يبني حزم Windows (.exe/.msi + `.sig`) وmacOS وLinux.
3. ينشئ مسودة إصدار GitHub مع `latest.json` — انشرها بعد المراجعة.
4. التطبيقات المثبتة ترى الإصدار الجديد وتعرض زر التحديث (توقيع الحزم إلزامي للتحديث).

## تحقق محلي

```bash
# بناء محلي موقّع (تحاكي ما يفعله CI):
TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/ai-quota-router.key)" \
TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
npx --yes @tauri-apps/cli@2 build
```

## ملاحظات

- `LOCAL_ROUTER_DISABLE_KEYRING=1` يجبر التطبيق على الخزنة المشفرة المحلية بدل مخزن نظام التشغيل (يستخدم في الاختبارات وCI).
- نسخ التصدير الاحتياطية المشفّرة (AQR1) مستقلة تماماً عن توقيع التحديث.
