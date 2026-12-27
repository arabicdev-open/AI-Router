    /* =========================================================================
       CAPABILITY & REQUIREMENT METADATA
       ========================================================================= */
    const CAPABILITIES = {
      text: { label: 'نصوص', icon: 'file-text' },
      code: { label: 'برمجة', icon: 'code-2' },
      vision: { label: 'رؤية', icon: 'eye' },
      reasoning: { label: 'تفكير', icon: 'brain' },
      fast: { label: 'سرعة فائقة', icon: 'zap' },
      realtime: { label: 'تفاعل لحظي', icon: 'radio' },
      image: { label: 'صور', icon: 'image' },
      audio: { label: 'صوتيات', icon: 'mic' },
      video: { label: 'فيديو', icon: 'video' },
      search: { label: 'بحث وزحف', icon: 'globe' },
      embed: { label: 'تضمين RAG', icon: 'database' }
    };


    const PROTOCOL_LABELS = { openai: 'OpenAI', anthropic: 'Anthropic أصلي', gemini: 'Gemini أصلي' };
    const I18N_TABS = {
      home: { ar: 'الرئيسية', en: 'Home' },
      lists: { ar: 'قوائمي الذكية', en: 'My Smart Lists' },
      models: { ar: 'مكتبة النماذج', en: 'Model Library' },
      providers: { ar: 'مزوّدو الخدمة', en: 'Providers' },
      analytics: { ar: 'الاستهلاك والإحصائيات', en: 'Usage & Analytics' },
      connect: { ar: 'ربط التطبيقات', en: 'Connect Apps' }
    };
    function t(ar, en) { return state.lang === 'en' ? en : ar; }
    function applyLang() {
      const isEn = state.lang === 'en';
      document.documentElement.dir = isEn ? 'ltr' : 'rtl';
      document.documentElement.lang = state.lang;
      document.querySelectorAll('.rail-item[data-tab]').forEach(b => {
        const entry = I18N_TABS[b.dataset.tab];
        const label = b.querySelector('span:not(.rail-pill)');
        if (entry && label) label.textContent = isEn ? entry.en : entry.ar;
      });
      document.querySelectorAll('.brand-title').forEach(el => { el.textContent = isEn ? 'Local AI Router' : 'موجّه الذكاء المحلي'; });
      const lt = document.getElementById('btnLangToggle');
      if (lt) {
        lt.setAttribute('title', isEn ? 'التبديل إلى العربية' : 'Switch to English');
        lt.setAttribute('aria-label', isEn ? 'التبديل إلى العربية' : 'Switch to English');
      }
      // Nav labels changed width: re-run the Priority+ balance.
      if (window.__navBalance) window.__navBalance();
    }
    function toggleLang() {
      state.lang = state.lang === 'en' ? 'ar' : 'en';
      try { localStorage.setItem('ai_router_lang', state.lang); } catch (_e) {}
      applyLang();
      renderAll();
      if (window.lucide) lucide.createIcons();
    }
    const PROVIDER_LINKS = {
      'p-google': { url: 'https://aistudio.google.com/docs/pricing', step: 'سجّل بحساب Google ثم اضغط Get API Key وانسخ المفتاح مباشرة.' },
      'p-groq': { url: 'https://console.groq.com/docs/rate-limits', step: 'أنشئ حساباً مجانياً في Groq Console ثم أنشئ مفتاح API من قسم API Keys.' },
      'p-groq-audio': { url: 'https://console.groq.com/docs/rate-limits', step: 'يعمل بنفس مفتاح Groq المجاني مع حصة صوتية مستقلة يومياً.' },
      'p-openrouter': { url: 'https://openrouter.ai/collections/free-models', step: 'سجّل في OpenRouter وأنشئ مفتاحاً ثم اختر النماذج المنتهية بـ :free فقط.' },
      'p-cloudflare': { url: 'https://developers.cloudflare.com/workers-ai/platform/pricing/', step: 'من لوحة Cloudflare أنشئ Workers AI Token ثم أدخل المفتاح هنا بصيغة ACCOUNT_ID:API_TOKEN لاستبدال {ID} تلقائياً.' },
      'p-cohere': { url: 'https://docs.cohere.com/docs/rate-limits', step: 'سجّل في Cohere Dashboard وانسخ مفتاح Trial المجاني مباشرة.' },
      'p-sambanova': { url: 'https://docs.sambanova.ai/docs/en/models/rate-limits', step: 'سجّل في SambaNova Cloud وأنشئ مفتاحاً مجانياً دون إضافة بطاقة.' },
      'p-requesty': { url: 'https://www.requesty.ai/pricing', step: 'سجّل في Requesty الأوروبية وأنشئ مفتاح API مجاني بـ 200 طلب يومياً.' },
      'p-ollama-cloud': { url: 'https://ollama.com/pricing', step: 'أنشئ حساب Ollama مجاني واستخرج مفتاح السحابة من إعدادات الحساب.' },
      'p-ovh': { url: 'https://docs.ovhcloud.com/en/guides/public-cloud/ai-machine-learning/ai-endpoints-capabilities', step: 'يمكنك التجربة فوراً بدون مفتاح (2 RPM) أو إنشاء مفتاح مجاني حتى 400 RPM.' },
      'p-pollinations': { url: 'https://gen.pollinations.ai/docs', step: 'الصور تعمل بلا تسجيل؛ وللنصوص والصوت أنشئ مفتاحاً مجانياً بأرصدة Quests.' },
      'p-llm7': { url: 'https://llm7.io/', step: 'يعمل مباشرة بلا مفتاح (10 RPM) أو بمفتاح مجاني من الموقع لرفع الحد إلى 40 RPM.' },
      'p-deepgram': { url: 'https://deepgram.com/pricing', step: 'سجّل في Deepgram لتحصل على $200 رصيد صوتي مجاني بلا تاريخ انتهاء.' },
      'p-assemblyai': { url: 'https://www.assemblyai.com/pricing', step: 'سجّل في AssemblyAI وانسخ مفتاح الـ API من الصفحة الرئيسية للوحة التحكم.' },
      'p-elevenlabs': { url: 'https://elevenlabs.io/pricing', step: 'سجّل في ElevenLabs ثم انتقل إلى Profile → API Keys (دون تشغيل VPN).' },
      'p-cartesia': { url: 'https://www.cartesia.ai/pricing', step: 'أنشئ حساب Cartesia مجانياً واستخرج المفتاح لتحصل على 20 ألف رصيد شهرياً.' },
      'p-fishaudio': { url: 'https://docs.fish.audio/developer-guide/models-pricing/pricing-and-rate-limits', step: 'سجّل في Fish Audio وأنشئ مفتاح API لاستخدام نموذج s3-pro-free مجاناً.' },
      'p-leonardo': { url: 'https://leonardo.ai/pricing', step: 'سجّل في Leonardo.ai وفعّل باقة API Custom المجانية (150 توكن يومياً).' },
      'p-stability': { url: 'https://docs.stability.ai/pricing', step: 'سجّل في Stability AI لتحصل على 25 رصيداً تجريبياً فورياً لاختبار التكامل.' },
      'p-voyage': { url: 'https://docs.voyageai.com/docs/pricing', step: 'سجّل في Voyage AI وأنشئ مفتاحاً للاستفادة من 200M توكن لكل نموذج voyage-4.' },
      'p-jina': { url: 'https://jina.ai/reader/', step: 'انسخ مفتاحاً مجانياً بـ 10M توكن أو استخدم Reader مباشرة بلا مفتاح.' },
      'p-tavily': { url: 'https://www.tavily.com/pricing', step: 'سجّل في Tavily وانسخ مفتاح البحث المجاني (1,000 رصيد تتجدد شهرياً).' },
      'p-exa': { url: 'https://exa.ai/pricing', step: 'سجّل في Exa.ai لتحصل على $10 شهرية متجددة + $10 مكافأة تسجيل.' },
      'p-firecrawl': { url: 'https://www.firecrawl.dev/pricing', step: 'أنشئ حساب Firecrawl مجانياً وانسخ المفتاح لتحويل الصفحات إلى Markdown.' },
      'p-interfaze': { url: 'https://interfaze.ai/', step: 'جرب بدون مفتاح أو أنشئ مفتاح Interfaze مجاني لـ OCR والبحث والترجمة.' },
      'p-nvidia': { url: 'https://build.nvidia.com/llms.txt', step: 'سجّل في NVIDIA Build واضغط Get API Key للحصول على ~1,000 رصيد تجريبي.' },
      'p-fireworks': { url: 'https://hokai.io/hub/tools/fireworks-ai', step: 'سجّل في Fireworks AI للحصول على رصيد بداية $1 بدون بطاقة.' },
      'p-zhipu': { url: 'https://docs.z.ai/guides/llm/glm-4.7', step: 'سجّل في بوابة z.ai الدولية برقم هاتفك وأنشئ مفتاحاً لنماذج Flash المجانية.' },
      'p-opencode': { url: 'https://opencode.ai/docs/console/models/', step: 'اربط حساب OpenCode المجاني واستخدمه حصراً داخل تطبيق OpenCode.' },
      'p-kilo': { url: 'https://kilo.ai/landing/free-models', step: 'أنشئ حساب Kilo مجاني لتفعيل النماذج الترويجية المتاحة داخل المنصة.' },
      'p-puter': { url: 'https://developer.puter.com/tutorials/free-unlimited-ai-api/', step: 'يُدمج عبر SDK المتصفح حيث يسجل المستخدم دخوله بحساب Puter.' },
      'p-minimax': { url: 'https://ficelle.ai/providers/siliconflow/', step: 'تحقق من الأرصدة الترويجية المتاحة في حساب MiniMax قبل الربط.' },
      'p-azure-speech': { url: 'https://azure.microsoft.com/en-us/pricing/details/speech/', step: 'أنشئ مورد Speech في Azure واختر طبقة التسعير F0 (المجانية) حصراً.' },
      'p-gcp-speech': { url: 'https://cloud.google.com/text-to-speech/pricing', step: 'فعّل API الصوت في Google Cloud مع ضبط سقف 95% هنا وتجنب STT V2.' },
      'p-aws-polly': { url: 'https://aws.amazon.com/polly/pricing/', step: 'فعّل Polly Standard الدائم واضبط منبّه إيقاف Neural بعد 11 شهراً.' },
      'p-brave': { url: 'https://api-dashboard.search.brave.com/documentation/pricing', step: 'سجّل في Brave Search API واضبط الحد هنا على 950 طلباً شهرياً لضمان $0.' },
      'p-cerebras': { url: 'https://inference-docs.cerebras.ai/support/rate-limits', step: 'فعّل تجربة الـ 30 يوماً ($5) وتأكد من تمرير max_completion_tokens.' },
      'p-vercel': { url: 'https://vercel.com/docs/ai-gateway/pricing', step: 'فعّل Vercel AI Gateway ولا تشترِ رصيداً إضافياً للحفاظ على الـ $5 الشهرية.' },
      'p-alibaba': { url: 'https://www.alibabacloud.com/help/en/model-studio/new-free-quota', step: 'اختر منطقة سنغافورة وفعّل خيار Free Quota Only فوراً قبل أول طلب.' },
      'p-scaleway': { url: 'https://www.scaleway.com/en/pricing/model-as-a-service/', step: 'أنشئ مفتاح Scaleway باريس واضبط الإيقاف الصلب هنا عند 980K توكن.' },
      'p-cloud-credits': { url: 'https://aws.amazon.com/bedrock/', step: 'فعّل أرصدة AWS/Azure (أو Azure للطلاب بلا بطاقة) مع سقف $190 هنا.' },
      'p-internlm': { url: 'https://internlm.intern-ai.org.cn/', step: 'سجّل في بوابة InternLM البحثية وتذكر تجديد المفتاح كل 6 أشهر.' },
      'p-siliconflow': { url: 'https://ficelle.ai/providers/siliconflow/', step: 'اختر البوابة الدولية (.com) للرصيد التجريبي $1 (المجاني الدائم حصري لـ .cn).' },
      'p-baidu-tencent': { url: 'https://openfreeapi.com/providers/tencent-hunyuan.html', step: 'مخصص للمستخدمين داخل الصين القارية ممن لديهم هوية وجوال صيني موثق.' },
      'p-openai-paid': { url: 'https://platform.openai.com/api-keys', step: 'أنشئ Project API Key من OpenAI وحدد سقف الصرف الشهري واليومي هنا.' }
    };

    const REQ_TYPES = {
      no_card: { label: 'مجاني فوراً (بدون بطاقة)', badge: 'badge-free', icon: 'shield-check' },
      card_required: { label: 'مجاني ببطاقة (بدون خصم)', badge: 'badge-warn', icon: 'credit-card' },
      custom_terms: { label: 'يتطلب شروطاً خاصة', badge: 'badge-accent', icon: 'file-warning' },
      geo_restricted: { label: 'متاح في مناطق محددة', badge: 'badge-danger', icon: 'map-pin-off' },
      paid: { label: 'مزود مدفوع', badge: 'badge-paid', icon: 'wallet' }
    };

    const TAB_TITLES = {
      home: 'الرئيسية — لوحة القيادة',
      lists: 'قوائمي الذكية التلقائي',
      models: 'مكتبة النماذج وقدراتها',
      providers: 'مزوّدو الخدمة والمفاتيح (44 مجانياً + مدفوع)',
      analytics: 'الاستهلاك والإحصائيات التفصيلية',
      connect: 'ربط التطبيقات الخارجية'
    };

    /* =========================================================================
       ALL 44 VERIFIED FREE PROVIDERS + PAID PROVIDER (Grounded Dec 2026)
       ========================================================================= */
    const INITIAL_PROVIDERS = [
      { id: 'p-google', name: 'Google AI Studio (Gemini)', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'تمنع Google إنشاء حسابات متعددة للتحايل على الحصة المجانية وقد تعلق المشاريع.', quotaSummary: 'تحديث يومي منتصف الليل (Pacific) — سياق حتى 1M توكن', reqDetails: 'حساب Google فقط، بدون بطاقة بنكية. متوافق OpenAI.', safeProcedure: 'لا يتطلب بطاقة أبداً في الطبقة المجانية؛ التوقف صلب عند بلوغ الحد اليومي ولا يُخصم أي سنت.', traps: ['تُستخدم مدخلات الباقة المجانية لتحسين منتجات Google (خارج أوروبا وبريطانيا وسويسرا).', 'الحدود النصية قد تتغير ديناميكياً داخل لوحة المشروع.'], baseUrl: 'https://generativelanguage.googleapis.com/v1beta/openai/', privacyNoTrain: false, models: [{ id: 'gemini-3.8-flash', name: 'Gemini 3.8 Flash', caps: ['text', 'code', 'vision', 'reasoning', 'fast'], ctx: '1M' }, { id: 'gemini-3.5-flash-lite', name: 'Gemini 3.5 Flash-Lite', caps: ['text', 'fast', 'vision'], ctx: '1M' }, { id: 'gemini-live', name: 'Gemini Live', caps: ['realtime', 'audio', 'vision', 'text'], ctx: '128K' }, { id: 'gemma-4', name: 'Gemma 4', caps: ['text', 'code', 'fast'], ctx: '128K' }] },
      { id: 'p-groq', name: 'Groq (LLMs)', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'الحدود على مستوى المنظمة (Org-level)؛ تعدد الحسابات المجانية مخالف للشروط.', quotaSummary: '10 RPM / 100 RPD / 8K TPM / 200K TPD', reqDetails: 'تسجيل مجاني بدون بطاقة بنكية. متوافق OpenAI.', safeProcedure: 'لا توجد بطاقة مربوطة؛ يعيد رمز 429 ويتوقف فوراً دون أي فوترة.', traps: ['خُفض السقف اليومي من 1,000 إلى 100 RPD أواخر 2026 بشكل مفاجئ.', 'أي حد يُستنفد أولاً (RPM أو TPM أو RPD) يوقف الطلبات فوراً.'], baseUrl: 'https://api.groq.com/openai/v1', privacyNoTrain: true, models: [{ id: 'gpt-oss-120b', name: 'GPT-OSS 120B (Groq LPU)', caps: ['text', 'code', 'reasoning', 'fast'], ctx: '128K' }, { id: 'qwen3.8-27b', name: 'Qwen 3.8 27B (Groq)', caps: ['text', 'code', 'fast'], ctx: '128K' }] },
      { id: 'p-groq-audio', name: 'Groq Audio (STT & TTS)', category: 'audio', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'يتشارك سياسة المنظمة مع حساب Groq المجاني.', quotaSummary: 'Whisper: ساعتان/يوم (30 د/ساعة) + Orpheus TTS: 3,600 TPD', reqDetails: 'بدون بطاقة بنكية، حصة مستقلة لكل نموذج صوتي.', safeProcedure: 'توقف صلب عند بلوغ الحد الصوتي اليومي، 0 سنت خصم.', traps: ['لكل نموذج حصة مستقلة؛ أي حد يُستنفد أولاً (RPM أو ثواني الصوت أو التوكن) يعيد 429.'], baseUrl: 'https://api.groq.com/openai/v1', privacyNoTrain: true, models: [{ id: 'whisper-large-v3-turbo', name: 'Whisper Large v3 Turbo', caps: ['audio', 'fast'], ctx: '2h/day' }, { id: 'orpheus-arabic-saudi', name: 'Orpheus Arabic Saudi TTS', caps: ['audio', 'realtime'], ctx: '3.6K TPD' }] },
      { id: 'p-openrouter', name: 'OpenRouter (:free)', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'تمنع OpenRouter تعدد الحسابات المجانية لرفع حد الـ 50 طلباً يومياً.', quotaSummary: '20 RPM / 50 RPD مجاناً (أو 1,000 RPD بعد شحن $10 لمرة واحدة)', reqDetails: 'لا بطاقة لـ 50 طلب/يوم. متوافق OpenAI.', safeProcedure: 'استخدم فقط النماذج المنتهية بلاحقة :free دون شحن رصيد ليبقى الاستهلاك $0.00.', traps: ['الطلبات الفاشلة تُحسب من السقف اليومي (50 RPD).', 'بعض النماذج المجانية تحتفظ بالبيانات وتدرّب عليها، وتُزال النماذج دون إشعار.'], baseUrl: 'https://openrouter.ai/api/v1', privacyNoTrain: false, models: [{ id: 'nemotron-3.5-free', name: 'Nemotron 3.5 (:free)', caps: ['text', 'code', 'reasoning'], ctx: '128K' }, { id: 'glm-5.3-free', name: 'GLM 5.3 (:free)', caps: ['text', 'code', 'vision'], ctx: '128K' }, { id: 'openrouter-free-auto', name: 'OpenRouter Auto (:free)', caps: ['text', 'code', 'fast'], ctx: '128K' }] },
      { id: 'p-cloudflare', name: 'Cloudflare Workers AI', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يمكن إنشاء عدة API Tokens لمشاريع مختلفة، لكن الحصة اليومية 10K Neurons على مستوى الحساب.', quotaSummary: '10,000 Neurons/يوم (تتجدد 00:00 UTC) عبر 50+ نموذجاً وصوراً', reqDetails: 'بدون بطاقة بنكية. متوافق OpenAI. يشمل نصوصاً وصور Flux.', safeProcedure: 'توقف صلب عند نفاد 10,000 Neurons يومياً دون أي فواتير مفاجئة.', traps: ['الحصة مشتركة بين جميع النماذج النصية وصور Flux.', 'النماذج الأضخم مثل DeepSeek V4 وKimi تتطلب باقة مدفوعة.'], baseUrl: 'https://api.cloudflare.com/client/v4/accounts/{ID}/ai/v1', privacyNoTrain: true, models: [{ id: 'llama-4-scout-cf', name: 'Llama 4 Scout (CF Edge)', caps: ['text', 'code', 'vision', 'fast'], ctx: '128K' }, { id: 'gpt-oss-120b', name: 'GPT-OSS 120B (CF Edge)', caps: ['text', 'code', 'reasoning'], ctx: '128K' }, { id: 'flux-2-dev-cf', name: 'FLUX.2 Dev (CF Images)', caps: ['image', 'fast'], ctx: 'Image' }] },
      { id: 'p-cohere', name: 'Cohere (Trial Key)', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'مفتاح التجربة مخصص لحساب واحد وللتقييم فقط.', quotaSummary: '1,000 طلب/شهر محادثة (20 RPM) + 2,000 Embed/دقيقة + 10 RPM Rerank', reqDetails: 'بدون بطاقة. توافق جزئي مع OpenAI.', safeProcedure: 'مفتاح Trial يتوقف تلقائياً عند بلوغ 1,000 طلب شهرياً بدون بطاقة.', traps: ['غير مصرح للإنتاج التجاري بمفتاح Trial (للتقييم والتجربة فقط).'], baseUrl: 'https://api.cohere.ai/compatibility/v1', privacyNoTrain: false, models: [{ id: 'command-a-plus', name: 'Command A+ (Trial)', caps: ['text', 'reasoning', 'search'], ctx: '256K' }, { id: 'cohere-embed-rerank', name: 'Cohere Embed & Rerank', caps: ['embed', 'search'], ctx: 'RAG' }] },
      { id: 'p-sambanova', name: 'SambaNova Cloud', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'مخصص للتقييم؛ إضافة بطاقة ترقي الحساب تلقائياً لباقة Developer.', quotaSummary: '20 RPM / 20 RPD / 200K TPD لكل نموذج', reqDetails: 'بدون بطاقة. معالجات RDU فائقة السرعة. متوافق OpenAI.', safeProcedure: 'لا تضف بطاقة بنكية ليبقى الحساب مجانياً تماماً بتوقف صلب عند 20 RPD.', traps: ['إضافة بطاقة بنكية ترقيك لباقة Developer المدفوعة.', 'مخصص للتجربة والتقييم فقط (Preview) وليس للإنتاج التجاري.'], baseUrl: 'https://api.sambanova.ai/v1', privacyNoTrain: true, models: [{ id: 'gpt-oss-120b', name: 'GPT-OSS 120B (SambaNova)', caps: ['text', 'code', 'fast', 'reasoning'], ctx: '128K' }, { id: 'gemma-4-31b-sn', name: 'Gemma 4 31B IT', caps: ['text', 'code', 'fast'], ctx: '128K' }] },
      { id: 'p-requesty', name: 'Requesty (بوابة أوروبية)', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم مفاتيح متعددة لتوزيع الطلبات داخل مشاريعك.', quotaSummary: '200 RPD على نماذج مجانية متجددة (استضافة فرانكفورت)', reqDetails: 'بدون بطاقة بنكية. متوافق OpenAI.', safeProcedure: 'توقف صلب عند 200 طلب يومياً دون بطاقة.', traps: ['الباقة المجانية لا تشمل ميزة BYOK أو Guardrails أو سجلات التدقيق.'], baseUrl: 'https://router.requesty.ai/v1', privacyNoTrain: true, models: [{ id: 'requesty-free-router', name: 'Requesty Free EU Router', caps: ['text', 'code', 'fast'], ctx: '128K' }] },
      { id: 'p-ollama-cloud', name: 'Ollama Cloud', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم إدارة مفاتيح متعددة لحسابك السحابي.', quotaSummary: 'حصة شهرية ابتدائية تتجدد شهرياً (Zero Data Retention)', reqDetails: 'لا بطاقة للباقة المجانية. متوافق OpenAI وOllama.', safeProcedure: 'تتوقف الحصة المجانية عند نفاد الرصيد الشهري دون خصم أو ترحيل.', traps: ['الحصة الابتدائية غير محددة رقمياً بدقة ولا يُرحّل المتبقي للشهر التالي.'], baseUrl: 'https://api.ollama.com/v1', privacyNoTrain: true, models: [{ id: 'ollama-cloud-qwen', name: 'Ollama Cloud Qwen/Llama', caps: ['text', 'code'], ctx: '128K' }] },
      { id: 'p-ovh', name: 'OVHcloud AI Endpoints', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يعمل حتى بدون مفتاح (2 RPM/IP) أو بمفاتيح مشاريع (400 RPM).', quotaSummary: 'بدون مفتاح: 2 RPM لكل IP | بمفتاح مجاني: 400 RPM', reqDetails: 'لا بطاقة للاستخدام المجهول. استضافة أوروبية GDPR.', safeProcedure: 'الطبقة المجانية الأوروبية لا تتطلب بطاقة في الوضع المجهول وتتوقف بـ 429.', traps: ['مخصص للتقييم في الطبقة المجانية بدون اتفاقية مستوى خدمة (SLA).'], baseUrl: 'https://oai.endpoints.kepler.ai.cloud.ovh.net/v1', privacyNoTrain: true, models: [{ id: 'ovh-mistral-eu', name: 'OVH European Open LLM', caps: ['text', 'code', 'fast'], ctx: '64K' }] },
      { id: 'p-pollinations', name: 'Pollinations.ai', category: 'image', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'الصور الكلاسيكية بدون مفتاح؛ النصوص والصوت عبر مفاتيح Quests المجانية.', quotaSummary: 'صور كلاسيكية مجانية (صورة/45ث، 768×768) + أرصدة Quests للنصوص', reqDetails: 'بدون بطاقة بنكية. مفتوح المصدر ومتوافق OpenAI.', safeProcedure: 'مجاني بالكامل دون وسيلة دفع؛ يعتمد على أرصدة Quests المجانية للنصوص.', traps: ['تغيّر جذري في 2026: النصوص والصوت لم تعد بلا مفتاح وتتطلب مفتاحاً من enter.pollinations.ai.', 'لا يوجد SLA وقد تتغير النماذج المتاحة.'], baseUrl: 'https://gen.pollinations.ai/v1', privacyNoTrain: false, models: [{ id: 'pollinations-flux', name: 'Pollinations Image (Keyless)', caps: ['image'], ctx: '768px' }, { id: 'pollinations-text', name: 'Pollinations Text (Quests)', caps: ['text', 'audio'], ctx: '32K' }] },
      { id: 'p-llm7', name: 'LLM7.io', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يعمل مجهولاً (10 RPM) أو بمفتاح مجاني (40 RPM).', quotaSummary: '5 نماذج مجانية (10 RPM مجهول / 40 RPM بمفتاح مجاني)', reqDetails: 'بدون بطاقة وبدون تسجيل إلزامي. متوافق OpenAI.', safeProcedure: 'لا توجد بطاقة مطلوبة؛ استهلاك مجاني بالكامل حتى حد الـ RPM.', traps: ['تُجمع بيانات الاستخدام المجهولة لتحسين النماذج.', 'المنصة تتجه تدريجياً لنظام الدفع المسبق ($5) للميزات الأعلى.'], baseUrl: 'https://api.llm7.io/v1', privacyNoTrain: false, models: [{ id: 'deepseek-v4.1-flash-llm7', name: 'DeepSeek v4.1 Flash (LLM7)', caps: ['text', 'code', 'fast'], ctx: '64K' }, { id: 'glm-5.3-flash-llm7', name: 'GLM 5.3 Flash (LLM7)', caps: ['text', 'fast'], ctx: '64K' }] },
      { id: 'p-deepgram', name: 'Deepgram', category: 'audio', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يمكن إنشاء عدة مفاتيح داخل نفس المشروع لإدارة التطبيقات.', quotaSummary: '$200 رصيد مجاني بلا انتهاء (~700+ ساعة تفريغ Nova-3 + Aura-2 TTS)', reqDetails: 'بدون بطاقة بنكية، مسموح تجارياً ضمن الرصيد.', safeProcedure: 'يتوقف الرصيد تلقائياً عند $0 دون بطاقة؛ يراقب التطبيق الرصيد المتبقي.', traps: ['حدود التزامن تختلف حسب المشروع والمنطقة.'], baseUrl: 'https://api.deepgram.com/v1', privacyNoTrain: true, models: [{ id: 'deepgram-nova-3', name: 'Deepgram Nova-3 STT', caps: ['audio', 'realtime', 'fast'], ctx: '700h+' }, { id: 'deepgram-aura-2', name: 'Deepgram Aura-2 TTS', caps: ['audio', 'realtime'], ctx: 'Voice' }] },
      { id: 'p-assemblyai', name: 'AssemblyAI', category: 'audio', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم مفاتيح API لكل بيئة عمل ضمن الرصيد التجريبي.', quotaSummary: '185 ساعة تفريغ مسجل + 333 ساعة بث مباشر (STT-3.7 / TTS-1.1)', reqDetails: 'بدون بطاقة بنكية للرصيد التجريبي.', safeProcedure: 'يتوقف عند استنفاد الساعات المجانية بدون بطاقة مربوطة.', traps: ['البث المباشر المجاني محدود بـ 5 اتصالات جديدة/دقيقة.', 'الصوت الستيريو يُحسب كقناتين (ضعف المدة).'], baseUrl: 'https://api.assemblyai.com/v2', privacyNoTrain: true, models: [{ id: 'assembly-stt-3.7', name: 'AssemblyAI STT-3.7', caps: ['audio', 'realtime'], ctx: '185h' }] },
      { id: 'p-elevenlabs', name: 'ElevenLabs', category: 'audio', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'تحظر ElevenLabs تعدد الحسابات المجانية وتغلق الحسابات عند استخدام VPN.', quotaSummary: '10,000 credits/شهر (~20 ألف حرف Turbo/Flash)', reqDetails: 'بدون بطاقة بنكية. دائم شهرياً.', safeProcedure: 'توقف صلب عند نفاد 10,000 رصيد شهرياً بدون بطاقة.', traps: ['غير تجاري فقط ويلزم ذكر المصدر (Attribution).', 'التزامن الأقصى 2، ويحظر غالباً شبكات VPN.'], baseUrl: 'https://api.elevenlabs.io/v1', privacyNoTrain: false, models: [{ id: 'eleven-flash-v2.5', name: 'ElevenLabs Flash v2.5 TTS', caps: ['audio', 'fast', 'realtime'], ctx: '20K ch/mo' }] },
      { id: 'p-cartesia', name: 'Cartesia', category: 'audio', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'حساب مجاني واحد للمطور؛ الرخصة التجارية تبدأ من Pro ($5/شهر).', quotaSummary: '20,000 credits/شهر (~27 دقيقة Sonic-3.6 TTS أو ~111 د Ink-2 STT)', reqDetails: 'بدون بطاقة بنكية + $1/شهر لوكلاء الصوت.', safeProcedure: 'توقف صلب عند الصفر دون أي خصم.', traps: ['غير تجاري فقط في الباقة المجانية.'], baseUrl: 'https://api.cartesia.ai', privacyNoTrain: true, models: [{ id: 'cartesia-sonic-3.6', name: 'Cartesia Sonic-3.6 TTS', caps: ['audio', 'realtime', 'fast'], ctx: '27m/mo' }] },
      { id: 'p-fishaudio', name: 'Fish Audio', category: 'audio', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'استخدام عادل بحساب واحد (5 طلبات متزامنة).', quotaSummary: 'نموذج API s3-pro-free بسعر $0 (5 تزامن) + 8,000 رصيد ويب/شهر', reqDetails: 'بدون بطاقة بنكية.', safeProcedure: 'نموذج s3-pro-free مسعّر بـ $0 تماماً بدون بطاقة.', traps: ['غير تجاري في الطبقة المجانية.', 'في الباقات المدفوعة الفوترة ببايتات UTF-8 (الحرف العربي = 2 بايت!).'], baseUrl: 'https://api.fish.audio/v1', privacyNoTrain: false, models: [{ id: 'fish-s3-pro-free', name: 'Fish Audio s3-pro-free', caps: ['audio', 'realtime'], ctx: '$0 Fair' }] },
      { id: 'p-leonardo', name: 'Leonardo.ai (API Custom)', category: 'image', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'حساب مجاني واحد يومياً (150 Fast Tokens).', quotaSummary: '150 Fast Tokens/يوم مجاناً (بدون ترحيل للرصيد)', reqDetails: 'بدون بطاقة بنكية.', safeProcedure: 'توقف تلقائي عند نفاد 150 توكن يومياً بدون بطاقة.', traps: ['الصور المنشأة على الباقة المجانية تكون عامة (Public).', 'قدرات توجيه محدودة؛ راجع شروط الاستخدام التجاري.'], baseUrl: 'https://cloud.leonardo.ai/api/rest/v1', privacyNoTrain: false, models: [{ id: 'leonardo-phoenix-free', name: 'Leonardo Phoenix (Free)', caps: ['image'], ctx: '150/day' }] },
      { id: 'p-stability', name: 'Stability AI', category: 'image', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'رصيد ترحيبي رمزي لحساب واحد فقط.', quotaSummary: '25 credits عند التسجيل ($0.25 — تكفي ~3 محاولات Stable Audio/Image)', reqDetails: 'بدون بطاقة للبدء.', safeProcedure: 'يتوقف فور نفاد الـ 25 نقطة بدون بطاقة.', traps: ['رصيد تجريبي رمزي للغاية، يناسب اختبار التكامل البرمجي فقط.'], baseUrl: 'https://api.stability.ai/v2beta', privacyNoTrain: true, models: [{ id: 'stable-image-ultra', name: 'Stable Image / Audio 3.0', caps: ['image', 'audio'], ctx: '25 cr' }] },
      { id: 'p-voyage', name: 'Voyage AI', category: 'search', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم مفاتيح متعددة؛ الرصيد الضخم 200M توكن لكل نموذج.', quotaSummary: '200M tokens مجاناً لكل نموذج (voyage-4 / code-4 / rerank-3) + 50M مالي/قانوني', reqDetails: 'بدون بطاقة بنكية، مسموح تجارياً.', safeProcedure: 'توقف عند نفاد الـ 200M توكن دون بطاقة؛ التزم بنماذج voyage-4 وrerank-3 فقط.', traps: ['فخ مهم: Batch API والنماذج القديمة (voyage-3) لا تستهلك من الرصيد المجاني!'], baseUrl: 'https://api.voyageai.com/v1', privacyNoTrain: true, models: [{ id: 'voyage-4', name: 'Voyage 4 Embeddings', caps: ['embed', 'code'], ctx: '200M tok' }] },
      { id: 'p-jina', name: 'Jina AI', category: 'search', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'كل مفتاح جديد يمنح 10M توكن؛ وReader يعمل بلا مفتاح (r.jina.ai/URL).', quotaSummary: '10M tokens/مفتاح (100 RPM) + Reader بدون مفتاح', reqDetails: 'بدون بطاقة، يعمل بدون مفتاح أو بمفتاح مجاني.', safeProcedure: 'مجاني بالكامل بلا بطاقة؛ يتوقف عند نفاد الـ 10M توكن.', traps: ['الرصيد مشترك بين Embeddings v5 وReranker v3.5 وReader.', 'تراخيص الاستضافة الذاتية التجارية تُباع منفصلة عبر Elastic منذ أغسطس 2026.'], baseUrl: 'https://api.jina.ai/v1', privacyNoTrain: true, models: [{ id: 'jina-reader-v5', name: 'Jina Reader & Embed v5', caps: ['search', 'embed', 'fast'], ctx: '10M tok' }] },
      { id: 'p-tavily', name: 'Tavily AI Search', category: 'search', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم عدة مفاتيح ضمن حصة 1,000 رصيد شهرياً.', quotaSummary: '1,000 credits/شهر للبحث والاستخراج والزحف (تتجدد يوم 1)', reqDetails: 'بدون بطاقة بنكية.', safeProcedure: 'توقف صلب عند نفاد الـ 1,000 رصيد دون أي فواتير مفاجئة.', traps: ['استهلاك النقاط يختلف بين البحث الأساسي (نقطة) والزحف العميق (نقاط متعددة).'], baseUrl: 'https://api.tavily.com', privacyNoTrain: true, models: [{ id: 'tavily-search', name: 'Tavily Agent Search', caps: ['search', 'fast'], ctx: '1K/mo' }] },
      { id: 'p-exa', name: 'Exa.ai', category: 'search', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم عدة مفاتيح لمشاريعك؛ 10 QPS و50 تزامن.', quotaSummary: '$10/شهر متجددة + $10 مكافأة تسجيل (~2,500 بحث Lite شهرياً)', reqDetails: 'بدون بطاقة بنكية، مسموح تجارياً.', safeProcedure: 'يتوقف عند نفاد الرصيد الشهري المجاني دون بطاقة.', traps: ['ميزة Zero Data Retention محصورة في الباقات المؤسسية ($1,000/شهر).'], baseUrl: 'https://api.exa.ai', privacyNoTrain: false, models: [{ id: 'exa-neural-search', name: 'Exa Neural Search', caps: ['search', 'fast'], ctx: '2.5K/mo' }] },
      { id: 'p-firecrawl', name: 'Firecrawl', category: 'search', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم مفاتيح مشاريع ضمن حصة 1,000 نقطة/شهر.', quotaSummary: '1,000 credits/شهر للزحف وتحويل الصفحات إلى Markdown/JSON', reqDetails: 'بدون بطاقة. يشمل SOC 2 وحجب PII مجاناً.', safeProcedure: 'توقف صلب عند نفاد الرصيد الشهري دون بطاقة.', traps: ['صفحات الخطأ 404/500 تستهلك نقطة من رصيدك.', 'صيغة JSON تضيف 4 نقاط إضافية لكل صفحة.'], baseUrl: 'https://api.firecrawl.dev/v1', privacyNoTrain: true, models: [{ id: 'firecrawl-scrape', name: 'Firecrawl Web-to-MD', caps: ['search'], ctx: '1K/mo' }] },
      { id: 'p-interfaze', name: 'Interfaze (JigsawStack)', category: 'search', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'allowed', multiKeyNote: 'يعمل بدون مفتاح (مقيّد بالـ IP) أو بمفاتيح مجانية حتى 50 req/s.', quotaSummary: 'OCR واستخراج بيانات وزحف وترجمة وتفريغ صوتي مجاني', reqDetails: 'بدون بطاقة. يعمل بمفتاح أو بدونه.', safeProcedure: 'توقف تلقائي عند بلوغ الحد دون بطاقة.', traps: ['تغيّر الاسم التجاري إلى Interfaze في مارس 2026؛ راجع صيغة احتساب التوكن (كانت 1ms = 1 توكن).'], baseUrl: 'https://api.interfaze.ai/v1', privacyNoTrain: true, models: [{ id: 'interfaze-ocr-suite', name: 'Interfaze OCR & Scrape', caps: ['vision', 'search', 'audio'], ctx: '50 r/s' }] },
      { id: 'p-nvidia', name: 'NVIDIA NIM (build.nvidia.com)', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'رصيد مطور تجريبي بحساب واحد للتطوير فقط.', quotaSummary: '~1,000 credits و~40 RPM عبر 80–100+ نموذج (DeepSeek، Llama، Kimi)', reqDetails: 'بدون بطاقة بنكية. متوافق OpenAI.', safeProcedure: 'يتوقف عند نفاد الـ 1,000 نقطة دون بطاقة أو خصم.', traps: ['للتطوير والنماذج الأولية فقط؛ الإنتاج التجاري يتطلب ترخيص NVIDIA AI Enterprise.'], baseUrl: 'https://integrate.api.nvidia.com/v1', privacyNoTrain: true, models: [{ id: 'nvidia-llama-4-maverick', name: 'Llama 4 Maverick (NIM)', caps: ['text', 'code', 'vision', 'reasoning'], ctx: '128K' }, { id: 'nvidia-deepseek-v4', name: 'DeepSeek V4 (NIM)', caps: ['text', 'code', 'reasoning'], ctx: '128K' }] },
      { id: 'p-fireworks', name: 'Fireworks AI', category: 'llm', billingMode: 'free', reqType: 'no_card', multiKeyPolicy: 'prohibited', multiKeyNote: 'رصيد بداية $1 لمرة واحدة لكل حساب جديد.', quotaSummary: '$1 رصيد بداية لمرة واحدة بدون بطاقة', reqDetails: 'بدون بطاقة للبدء. متوافق OpenAI.', safeProcedure: 'يتوقف الحساب فور نفاد الـ $1 ولا يُخصم شيء دون إضافة وسيلة دفع.', traps: ['لا توجد باقة مجانية متجددة؛ مناسب لاختبار السرعة فقط.'], baseUrl: 'https://api.fireworks.ai/inference/v1', privacyNoTrain: true, models: [{ id: 'fireworks-qwen-fast', name: 'Qwen 3.8 Fast (Fireworks)', caps: ['text', 'code', 'fast'], ctx: '128K' }] },
      // Custom Terms
      { id: 'p-zhipu', name: 'Zhipu AI / Z.ai', category: 'llm', billingMode: 'free', reqType: 'custom_terms', multiKeyPolicy: 'prohibited', multiKeyNote: 'مرتبط بالتحقق الهاتفي؛ التزامن ديناميكي على مستوى الحساب.', quotaSummary: 'GLM-4.7-Flash (200K سياق) وGLM-4.6V-Flash (رؤية) بسعر $0/مليون توكن', reqDetails: 'شروط مخصصة: لا بطاقة، لكن يتطلب تحقق رقم هاتف دولي (لا يشترط هوية صينية).', safeProcedure: 'استخدم نماذج Flash المسعّرة بـ $0 فقط دون شحن رصيد ليبقى الخصم 0 سنت.', traps: ['القيود تعتمد على التزامن الديناميكي لا RPM ثابت وقد تتباطأ وقت الذروة.', 'البنية التحتية في الصين (راجع متطلبات الامتثال للبيانات الحساسة).'], baseUrl: 'https://api.z.ai/api/paas/v4/', privacyNoTrain: false, models: [{ id: 'glm-4.7-flash', name: 'GLM-4.7-Flash ($0)', caps: ['text', 'code', 'reasoning'], ctx: '200K' }, { id: 'glm-4.6v-flash', name: 'GLM-4.6V-Flash Vision ($0)', caps: ['vision', 'text'], ctx: '128K' }] },
      { id: 'p-opencode', name: 'OpenCode Console / Zen', category: 'llm', billingMode: 'free', reqType: 'custom_terms', multiKeyPolicy: 'prohibited', multiKeyNote: 'مرتبط بحساب عميل OpenCode الرسمي.', quotaSummary: '10+ نماذج مجانية متغيرة (deepseek-v4.1-flash-free وnemotron-3.5)', reqDetails: 'شرط صارم: النماذج المجانية محصورة للاستخدام داخل عميل OpenCode فقط.', safeProcedure: 'بدون بطاقة؛ استخدمه فقط مع عميل OpenCode لتفادي الحظر.', traps: ['قيد صارم: لا تعمل النماذج المجانية بحرية من تطبيقات خارجية؛ الحدود غير منشورة.'], baseUrl: 'https://opencode.ai/zen/v1', privacyNoTrain: false, models: [{ id: 'opencode-deepseek-free', name: 'DeepSeek v4.1 Flash (OpenCode)', caps: ['code', 'text', 'fast'], ctx: '128K' }] },
      { id: 'p-kilo', name: 'Kilo (Kilo Code)', category: 'llm', billingMode: 'free', reqType: 'custom_terms', multiKeyPolicy: 'prohibited', multiKeyNote: 'عروض ترويجية داخل حساب Kilo المجاني.', quotaSummary: 'مجموعة ترويجية صغيرة متغيرة (مثل Nemotron 3.5 Super VL) بحدود ديناميكية', reqDetails: 'شرط مخصص: حساب Kilo مجاني والعمل داخل المنصة.', safeProcedure: 'لا بطاقة مطلوبة؛ يتوقف عند انتهاء العرض الترويجي دون خصم.', traps: ['تنتهي العروض الترويجية للنماذج المجانية دون إشعار مسبق وقد تنخفض لنموذجين فقط.'], baseUrl: 'https://api.kilocode.ai/v1', privacyNoTrain: false, models: [{ id: 'kilo-nemotron-vl', name: 'Nemotron 3.5 Super VL (Kilo)', caps: ['code', 'vision', 'text'], ctx: '128K' }] },
      { id: 'p-puter', name: 'Puter.js (المستخدم يدفع)', category: 'llm', billingMode: 'free', reqType: 'custom_terms', multiKeyPolicy: 'allowed', multiKeyNote: 'كل مستخدم نهائي يستهلك من حصته الخاصة بحساب Puter.', quotaSummary: 'وصول لـ 400+ نموذج (GPT-5.5، Claude، Gemini، Grok) بتكلفة $0 على المطور', reqDetails: 'شرط مخصص: ليس API خادمي (Backend)؛ يعمل عبر SDK في المتصفح بتسجيل دخول المستخدم.', safeProcedure: 'تكلفة $0 على المطور بدون بطاقة لأن المستخدم النهائي يغطي استهلاكه عبر حسابه.', traps: ['لا يمكن استدعاؤه كـ Backend REST API تقليدي من السيرفر.'], baseUrl: 'https://js.puter.com/v2/', privacyNoTrain: true, models: [{ id: 'puter-multi-400', name: 'Puter.js 400+ Models SDK', caps: ['text', 'code', 'vision', 'image'], ctx: 'Browser SDK' }] },
      { id: 'p-minimax', name: 'MiniMax (ترويجي)', category: 'llm', billingMode: 'free', reqType: 'custom_terms', multiKeyPolicy: 'prohibited', multiKeyNote: 'أرصدة ترويجية متغيرة لكل حساب.', quotaSummary: 'أرصدة ترويجية متغيرة لنماذج MiniMax النصية والصوتية', reqDetails: 'شرط مخصص: قيود ترخيص أوزان MiniMax M2.7 تمنع الاستضافة التجارية بدون إذن.', safeProcedure: 'راقب الرصيد الترويجي واضبط الإيقاف الصلب في التطبيق قبل وصوله للصفر.', traps: ['الأرصدة الترويجية متغيرة وتنتهي؛ رخصة MiniMax M2.7 تقيد الاستضافة التجارية.'], baseUrl: 'https://api.minimax.chat/v1', privacyNoTrain: false, models: [{ id: 'minimax-m2.7', name: 'MiniMax M2.7', caps: ['text', 'audio', 'video'], ctx: '128K' }] },
      // Card Required + Zero-Charge Safe Procedure
      { id: 'p-azure-speech', name: 'Azure AI Speech (F0)', category: 'audio', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'مورد F0 مجاني واحد لكل اشتراك Azure.', quotaSummary: '5 ساعات/شهر تفريغ فوري + 0.5M حرف Neural TTS + 5 ساعات ترجمة صوتية', reqDetails: 'يتطلب بطاقة بنكية لتفعيل حساب Azure ثم اختيار طبقة F0 (Free).', safeProcedure: 'الإجراء الآمن ($0.00): اختر طبقة التسعير F0 حصراً — تتميز بتوقف صلب ولا تُرقّى تلقائياً للمدفوع.', traps: ['لا يشمل التفريغ المجمّع (Batch) ولا الأصوات HD.', 'اختيار طبقة S0 بالخطأ يبدأ الفوترة فوراً.'], baseUrl: 'https://eastus.api.cognitive.microsoft.com', privacyNoTrain: true, models: [{ id: 'azure-neural-tts-f0', name: 'Azure Neural TTS & STT (F0)', caps: ['audio', 'realtime'], ctx: '5h + 0.5M' }] },
      { id: 'p-gcp-speech', name: 'Google Cloud TTS & STT', category: 'audio', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'allowed', multiKeyNote: 'الحصة المجانية مشتركة على مستوى حساب الفوترة السحابي.', quotaSummary: 'TTS: 4M Standard + 1M Neural2/Chirp 3 HD | STT V1: 60 دقيقة/شهر', reqDetails: 'يتطلب حساب فوترة ببطاقة بنكية في Google Cloud.', safeProcedure: 'الإجراء الآمن ($0.00): فعّل الإيقاف الصلب في تطبيقنا عند 95% من الحد + تجنب STT V2 وGemini TTS نهائياً + اربط Budget Alert.', traps: ['فخ فوترة صامتة: إصدار STT V2 وGemini TTS ليس لهما حصة مجانية!', 'تجاوز الحد المجاني يُخصم تلقائياً من البطاقة ما لم يوقفه تطبيقنا.'], baseUrl: 'https://texttospeech.googleapis.com/v1', privacyNoTrain: true, models: [{ id: 'gcp-chirp3-tts', name: 'Google Chirp 3 HD / Neural2 TTS', caps: ['audio'], ctx: '1M ch/mo' }, { id: 'gcp-stt-v1', name: 'Google Cloud STT V1', caps: ['audio'], ctx: '60m/mo' }] },
      { id: 'p-aws-polly', name: 'Amazon Polly & Transcribe', category: 'audio', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'طبقة AWS Free Tier مرتبطة بحساب AWS واحد.', quotaSummary: 'Polly Standard: 5M حرف/شهر (دائم) + Neural 1M وTranscribe 60 د/شهر (أول 12 شهراً)', reqDetails: 'يتطلب بطاقة بنكية لتفعيل حساب AWS.', safeProcedure: 'الإجراء الآمن ($0.00): اضبط سقف 4.8M حرف/شهر في تطبيقنا، وفعّل منبّه إيقاف Neural وTranscribe بعد 11 شهراً من أول استخدام.', traps: ['تنتهي مجانية Neural وTranscribe بعد 12 شهراً من أول استخدام وتبدأ الفوترة تلقائياً.', 'ميزات الإخفاء والنماذج المخصصة مستثناة من المجانية.'], baseUrl: 'https://polly.us-east-1.amazonaws.com', privacyNoTrain: true, models: [{ id: 'aws-polly-std', name: 'Amazon Polly Standard (دائم)', caps: ['audio'], ctx: '5M ch/mo' }] },
      { id: 'p-brave', name: 'Brave Search API', category: 'search', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'الرصيد الشهري $5 مربوط بحساب فوترة واحد.', quotaSummary: '$5/شهر مجاناً لكل منتج (~1,000 طلب بحث شهرياً بسرعة 50 QPS)', reqDetails: 'بطاقة بنكية إلزامية للتسجيل (لا توجد باقة بدون بطاقة).', safeProcedure: 'الإجراء الآمن ($0.00): يفرض تطبيقنا سقفاً صلباً عند 950 طلب/شهر (أقل من $5) لمنع أي تجاوز أو خصم من البطاقة.', traps: ['فخ الفوترة التلقائية: أي طلب فوق رصيد الـ $5 الشهري يُخصم فوراً من البطاقة.'], baseUrl: 'https://api.search.brave.com/res/v1', privacyNoTrain: true, models: [{ id: 'brave-llm-search', name: 'Brave Web & LLM Context', caps: ['search', 'fast'], ctx: '1K/mo' }] },
      { id: 'p-cerebras', name: 'Cerebras Inference (تجربة 30 يوماً)', category: 'llm', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'تجربة 30 يوماً مرة واحدة لكل حساب وبطاقة.', quotaSummary: '$5 صالحة لـ 30 يوماً (qwen-3.8-27b حتى 300 RPM وgpt-oss-120b حتى 1M TPD)', reqDetails: 'بطاقة بنكية إلزامية (أُلغيت الباقة المجانية الدائمة).', safeProcedure: 'الإجراء الآمن ($0.00): يمرر تطبيقنا max_completion_tokens تلقائياً ويوقف المفتاح عند $4.80 أو اليوم 29.', traps: ['فخ تقني: عدم تمرير max_completion_tokens يحجز 16,000 توكن مسبقاً فيسبب خطأ 429!', 'تنتهي التجربة بعد 30 يوماً.'], baseUrl: 'https://api.cerebras.ai/v1', privacyNoTrain: true, models: [{ id: 'gpt-oss-120b', name: 'GPT-OSS 120B (Cerebras)', caps: ['text', 'code', 'fast', 'reasoning'], ctx: '1M TPD' }, { id: 'qwen-3.8-27b-cb', name: 'Qwen 3.8 27B (Cerebras)', caps: ['text', 'code', 'fast'], ctx: '300 RPM' }] },
      { id: 'p-vercel', name: 'Vercel AI Gateway', category: 'llm', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'رصيد $5 شهري لحساب Vercel واحد.', quotaSummary: '$5/شهر لنماذج مختارة مع ZDR مجاناً (توافق OpenAI وAnthropic)', reqDetails: 'بطاقة بنكية إلزامية للتحقق.', safeProcedure: 'الإجراء الآمن ($0.00): لا تشترِ أي رصيد إضافي أبداً، وفعّل سقف تطبيقنا عند $4.80/شهر.', traps: ['فخ الترقية القاتل: بمجرد شرائك أي رصيد إضافي، يتوقف رصيد الـ $5 المجاني الشهري نهائياً للأبد!'], baseUrl: 'https://ai-gateway.vercel.sh/v1', privacyNoTrain: true, models: [{ id: 'vercel-gw-auto', name: 'Vercel Gateway Multi-Model', caps: ['text', 'code', 'reasoning'], ctx: '$5/mo' }] },
      { id: 'p-alibaba', name: 'Alibaba Model Studio (Qwen)', category: 'llm', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'حصة 1M توكن لكل نموذج لمدة 90 يوماً لحساب سحابي دولي واحد.', quotaSummary: '1M tokens مجاناً لكل نموذج Qwen لمدة 90 يوماً (منطقة سنغافورة)', reqDetails: 'حساب سحابي دولي ببطاقة للتحقق (منطقة سنغافورة الدولية).', safeProcedure: 'الإجراء الآمن ($0.00): فعّل خيار «Free Quota Only» من لوحة Alibaba فوراً قبل أول طلب + سقف تطبيقنا عند 950K توكن.', traps: ['فخ الفوترة الصامتة: وضع «Free Quota Only» معطّل افتراضياً؛ إن لم تفعّله ستُحاسَب تلقائياً فور نفاد الحصة!'], baseUrl: 'https://dashscope-intl.aliyuncs.com/compatible-mode/v1', privacyNoTrain: true, models: [{ id: 'qwen-3.8-max', name: 'Qwen 3.8 Max (90d Free)', caps: ['text', 'code', 'reasoning'], ctx: '1M tok' }, { id: 'qwen-vl-max', name: 'Qwen VL Max (Vision)', caps: ['vision', 'video', 'text'], ctx: '1M tok' }] },
      { id: 'p-scaleway', name: 'Scaleway Generative APIs', category: 'llm', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'حصة لمرة واحدة مرتبطة بحساب Scaleway الأوروبي.', quotaSummary: '1M tokens + 60 دقيقة تفريغ صوتي (باريس — خصوصية أوروبية صارمة)', reqDetails: 'بطاقة بنكية إلزامية عند إنشاء الحساب.', safeProcedure: 'الإجراء الآمن ($0.00): فعّل الإيقاف الصلب في تطبيقنا عند 980,000 توكن و58 دقيقة صوت قبل التوكن رقم 1,000,001.', traps: ['فخ التوكن رقم 1,000,001: حصة لمرة واحدة فقط وتبدأ الفوترة تلقائياً فور تجاوز المليون!'], baseUrl: 'https://api.scaleway.ai/v1', privacyNoTrain: true, models: [{ id: 'scaleway-eu-llm', name: 'Scaleway Paris Open LLM', caps: ['text', 'code', 'audio'], ctx: '1M tok' }] },
      { id: 'p-cloud-credits', name: 'Amazon Bedrock / Azure Foundry', category: 'llm', billingMode: 'free', reqType: 'card_required', multiKeyPolicy: 'prohibited', multiKeyNote: 'أرصدة سحابية مرة واحدة لكل حساب جديد (أو حساب جامعي للطلاب).', quotaSummary: 'AWS: $200 (6 أشهر) | Azure: $200 (30 يوماً) أو $100 للطلاب (12 شهراً بدون بطاقة)', reqDetails: 'بطاقة بنكية إلزامية (باستثناء Azure for Students ببريد جامعي بدون بطاقة).', safeProcedure: 'الإجراء الآمن ($0.00): استخدم Azure for Students بدون بطاقة إن أمكن، أو اضبط سقف تطبيقنا عند $190 + إيقاف قبل يومين من انتهاء المدة.', traps: ['تنتهي الأرصدة بانتهاء المدة أو الرصيد وتتحول للفوترة العادية؛ النماذج الضخمة تستهلك الرصيد بسرعة.'], baseUrl: 'https://bedrock-runtime.us-east-1.amazonaws.com', privacyNoTrain: true, models: [{ id: 'bedrock-claude-credit', name: 'Bedrock / Foundry Models', caps: ['text', 'code', 'vision', 'reasoning'], ctx: '$200 cr' }] },
      // Geo / ID Restricted
      { id: 'p-internlm', name: 'InternLM / Intern AI', category: 'llm', billingMode: 'free', reqType: 'geo_restricted', multiKeyPolicy: 'prohibited', multiKeyNote: 'بوابة مختبر شنغهاي البحثية؛ المفتاح تنتهي صلاحيته كل 6 أشهر.', quotaSummary: '~500K tokens/يوم (intern-latest، Intern-S2، internvl-latest)', reqDetails: 'النطاق الجغرافي: الصين (بوابة صينية بالأساس، قد تواجه الأرقام الدولية قيوداً في التسجيل).', safeProcedure: 'لا يتطلب بطاقة بنكية؛ مجاني بحثي بالكامل ولا يوجد خصم مالي.', traps: ['تنتهي صلاحية المفتاح كل 6 أشهر ويحتاج تجديداً.', 'موجّه للأبحاث؛ التسجيل بأرقام غير صينية قد يتعثر.'], baseUrl: 'https://chat.intern-ai.org.cn/api/v1', privacyNoTrain: false, models: [{ id: 'intern-s2', name: 'Intern-S2 / InternVL', caps: ['text', 'vision', 'reasoning'], ctx: '500K/d' }] },
      { id: 'p-siliconflow', name: 'SiliconFlow (.com / .cn)', category: 'llm', billingMode: 'free', reqType: 'geo_restricted', multiKeyPolicy: 'prohibited', multiKeyNote: 'مفاتيح البوابة الدولية (.com) والصينية (.cn) منفصلة تماماً.', quotaSummary: 'الدولي (.com): $1 تجريبي فقط | الصيني (.cn): نماذج مجانية دائمة', reqDetails: 'النطاق الجغرافي: المجاني الدائم محصور بالبوابة الصينية (.cn) ويتطلب هوية ورقم جوال صيني.', safeProcedure: 'على البوابة الدولية (.com) يتوقف عند نفاد الـ $1 بدون بطاقة.', traps: ['مفاتيح .com و .cn غير متوافقة مع بعضها البعض.', 'البوابة الدولية لا تملك طبقة مجانية دائمة.'], baseUrl: 'https://api.siliconflow.com/v1', privacyNoTrain: false, models: [{ id: 'siliconflow-deepseek', name: 'DeepSeek / Qwen (SiliconFlow)', caps: ['text', 'code'], ctx: '$1 / .cn' }] },
      { id: 'p-baidu-tencent', name: 'Baidu Qianfan / Tencent Hunyuan', category: 'llm', billingMode: 'free', reqType: 'geo_restricted', multiKeyPolicy: 'prohibited', multiKeyNote: 'مرتبط بتوثيق الهوية الصينية الحقيقية (Real-Name Verification).', quotaSummary: 'ERNIE-Speed-8K وHunyuan-lite (256K سياق) مجانيان دائماً + 1M توكن تجريبي', reqDetails: 'النطاق الجغرافي: الصين القارية فقط — يتطلب هوية صينية حقيقية ورقم جوال صيني.', safeProcedure: 'لا يتطلب بطاقة للنماذج المجانية، لكنه غير متاح عملياً خارج الصين.', traps: ['غير متاح للمطورين الدوليين بدون هوية وجوال صيني موثق.'], baseUrl: 'https://qianfan.baidubce.com/v2', privacyNoTrain: false, models: [{ id: 'hunyuan-lite-256k', name: 'Hunyuan-Lite 256K / ERNIE', caps: ['text', 'fast'], ctx: '256K' }] },
      // Paid Provider Sample
      { id: 'p-openai-paid', name: 'OpenAI API (مدفوع — خطة المطورين)', category: 'llm', billingMode: 'paid', reqType: 'paid', multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم إنشاء مفاتيح متعددة لكل مشروع مع حدود ميزانية مستقلة لكل مفتاح.', quotaSummary: 'مخصص حسب خطتك (مثلاً 50,000 توكن/دقيقة + سقف شهري تحدده بنفسك)', reqDetails: 'مزود مدفوع: تحكّم كامل في سقف الصرف الشهري واليومي وحدود التوكن لكل مفتاح.', safeProcedure: 'إدارة مدفوعة مخصصة: يتوقف المفتاح تلقائياً ويبدّل للتالي فور بلوغ السقف الذي تحدده أنت.', traps: ['بدون تحديد سقف شهري في التطبيق قد يرتفع الاستهلاك مع وكلاء البرمجة التلقائية.'], baseUrl: 'https://api.openai.com/v1', privacyNoTrain: true, models: [{ id: 'gpt-5.4-codex', name: 'GPT-5.4 / Codex', caps: ['text', 'code', 'vision', 'reasoning'], ctx: '400K' }, { id: 'gpt-5-mini', name: 'GPT-5 Mini', caps: ['text', 'code', 'fast', 'vision'], ctx: '200K' }] }
    ];

    const PAID_TEMPLATES = [
      { name: 'OpenAI — خطة المطورين (50K TPM)', baseUrl: 'https://api.openai.com/v1', models: 'gpt-5.4, gpt-5-mini' },
      { name: 'Anthropic (Claude API)', baseUrl: 'https://api.anthropic.com/v1', models: 'claude-4.5-sonnet, claude-4.5-haiku' },
      { name: 'DeepSeek Direct API', baseUrl: 'https://api.deepseek.com/v1', models: 'deepseek-chat, deepseek-reasoner' },
      { name: 'xAI (Grok API)', baseUrl: 'https://api.x.ai/v1', models: 'grok-4, grok-4-fast' },
      { name: 'Mistral Paid API', baseUrl: 'https://api.mistral.ai/v1', models: 'mistral-large, codestral' }
    ];

    /* =========================================================================
       STATE (ALWAYS DEFAULTS TO DARK MODE)
       ========================================================================= */
    const INITIAL_STATE = {
      activeTab: 'home',
      lang: (function () { try { return localStorage.getItem('ai_router_lang') || 'ar'; } catch (_e) { return 'ar'; } })(),
      theme: 'dark',
      floatingCollapsed: true,
      providers: JSON.parse(JSON.stringify(INITIAL_PROVIDERS)),
      keys: [
        { id: 'k-gemini-1', providerId: 'p-google', name: 'مفتاح Gemini الرئيسي', billingType: 'free', secretMasked: 'AIzaSy...8fK2', status: 'active', zeroChargeGuard: true, rpmLimit: 15, tpmLimit: 250000, rpdLimit: 500, usedRpd: 184, usedTokens: 412000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: 'منتصف الليل (Pacific)', latencyMs: 420 },
        { id: 'k-groq-1', providerId: 'p-groq', name: 'Groq السريع (شخصي)', billingType: 'free', secretMasked: 'gsk_9a...4LmP', status: 'active', zeroChargeGuard: true, rpmLimit: 10, tpmLimit: 8000, rpdLimit: 100, usedRpd: 78, usedTokens: 134000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: '00:00 UTC', latencyMs: 190 },
        { id: 'k-cf-1', providerId: 'p-cloudflare', name: 'Cloudflare حصة الحافة #1', billingType: 'free', secretMasked: 'cf_tok...19Qx', status: 'active', zeroChargeGuard: true, rpmLimit: 60, tpmLimit: 100000, rpdLimit: 10000, usedRpd: 3420, usedTokens: 289000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: '00:00 UTC (Neurons)', latencyMs: 310 },
        { id: 'k-cf-2', providerId: 'p-cloudflare', name: 'Cloudflare حصة الصور #2', billingType: 'free', secretMasked: 'cf_tok...77Zm', status: 'active', zeroChargeGuard: true, rpmLimit: 60, tpmLimit: 100000, rpdLimit: 10000, usedRpd: 1200, usedTokens: 96000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: '00:00 UTC (Neurons)', latencyMs: 340 },
        { id: 'k-sambanova-1', providerId: 'p-sambanova', name: 'SambaNova احتياطي سريع', billingType: 'free', secretMasked: 'sn_key...31Vb', status: 'active', zeroChargeGuard: true, rpmLimit: 20, tpmLimit: 120000, rpdLimit: 20, usedRpd: 6, usedTokens: 54000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: 'يومي', latencyMs: 240 },
        { id: 'k-openrouter-1', providerId: 'p-openrouter', name: 'OpenRouter (:free)', billingType: 'free', secretMasked: 'sk-or-...22Wp', status: 'active', zeroChargeGuard: true, rpmLimit: 20, tpmLimit: 60000, rpdLimit: 50, usedRpd: 29, usedTokens: 118000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: '00:00 UTC', latencyMs: 610 },
        { id: 'k-openai-dev-1', providerId: 'p-openai-paid', name: 'خطة OpenAI للمطورين (50K)', billingType: 'paid', secretMasked: 'sk-proj...91Kd', status: 'active', zeroChargeGuard: false, rpmLimit: 500, tpmLimit: 50000, rpdLimit: 5000, usedRpd: 142, usedTokens: 620000, monthlyBudgetUsd: 25, dailyBudgetUsd: 3, spentUsd: 4.18, inputPricePer1M: 2.5, outputPricePer1M: 10.0, capAction: 'stop_and_failover', resetLabel: 'شهري (سقف $25)', latencyMs: 480 },
        { id: 'k-openai-dev-2', providerId: 'p-openai-paid', name: 'OpenAI مفتاح الطوارئ ($10)', billingType: 'paid', secretMasked: 'sk-proj...44Rt', status: 'active', zeroChargeGuard: false, rpmLimit: 200, tpmLimit: 30000, rpdLimit: 2000, usedRpd: 18, usedTokens: 82000, monthlyBudgetUsd: 10, dailyBudgetUsd: 1.5, spentUsd: 0.62, inputPricePer1M: 0.4, outputPricePer1M: 1.6, capAction: 'stop_and_failover', resetLabel: 'شهري (سقف $10)', latencyMs: 390 },
        { id: 'k-deepgram-1', providerId: 'p-deepgram', name: 'Deepgram $200 مجاني', billingType: 'free', secretMasked: 'dg_88a...55Ln', status: 'active', zeroChargeGuard: true, rpmLimit: 40, tpmLimit: 100000, rpdLimit: 1000, usedRpd: 44, usedTokens: 64000, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0, inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover', resetLabel: 'رصيد بلا انتهاء', latencyMs: 280 }
      ],
      lists: [
        { id: 'list-coding', name: 'البرمجة والوكلاء', slug: 'coding', desc: 'لتطبيقات البرمجة مثل OpenCode وClaude Code — نفس النموذج مكرر عبر عدة مزودين ومفاتيح ثم احتياطي مدفوع.', requiredCaps: ['code'], privacyOnly: false, noConsecutiveProvider: false, activeIndex: 0, failovers: 7, items: [{ uid: 'ci-1', providerId: 'p-groq', keyId: 'k-groq-1', modelId: 'gpt-oss-120b' }, { uid: 'ci-2', providerId: 'p-cloudflare', keyId: 'k-cf-1', modelId: 'gpt-oss-120b' }, { uid: 'ci-3', providerId: 'p-sambanova', keyId: 'k-sambanova-1', modelId: 'gpt-oss-120b' }, { uid: 'ci-4', providerId: 'p-openai-paid', keyId: 'k-openai-dev-1', modelId: 'gpt-5.4-codex' }] },
        { id: 'list-general', name: 'الاستخدام العام والوكلاء', slug: 'general', desc: 'للمحادثات اليومية ووكلاء المهام مثل Hermes — سياق طويل وتبديل تلقائي سلس.', requiredCaps: ['text'], privacyOnly: false, noConsecutiveProvider: true, activeIndex: 0, failovers: 4, items: [{ uid: 'gi-1', providerId: 'p-google', keyId: 'k-gemini-1', modelId: 'gemini-3.8-flash' }, { uid: 'gi-2', providerId: 'p-openrouter', keyId: 'k-openrouter-1', modelId: 'nemotron-3.5-free' }, { uid: 'gi-3', providerId: 'p-cloudflare', keyId: 'k-cf-1', modelId: 'llama-4-scout-cf' }, { uid: 'gi-4', providerId: 'p-openai-paid', keyId: 'k-openai-dev-2', modelId: 'gpt-5-mini' }] },
        { id: 'list-design', name: 'التصميم والوسائط والصوت', slug: 'design', desc: 'لتطبيقات التصميم وإنتاج المحتوى مثل ComfyUI وOpenDesign — صور ورؤية وصوتيات.', requiredCaps: ['image'], privacyOnly: false, noConsecutiveProvider: false, activeIndex: 0, failovers: 2, items: [{ uid: 'di-1', providerId: 'p-cloudflare', keyId: 'k-cf-2', modelId: 'flux-2-dev-cf' }, { uid: 'di-2', providerId: 'p-google', keyId: 'k-gemini-1', modelId: 'gemini-3.8-flash' }, { uid: 'di-3', providerId: 'p-deepgram', keyId: 'k-deepgram-1', modelId: 'deepgram-nova-3' }] }
      ],
      selectedListId: 'list-coding',
      aliases: [
        { alias: 'gpt-4o', targetSlug: 'coding' },
        { alias: 'claude-sonnet', targetSlug: 'general' }
      ],
      connectedApps: [
        { id: 'app-opencode', name: 'OpenCode', listSlug: 'coding', requests: 312, tokens: 740000, paidUsd: 2.85, savedUsd: 6.40 },
        { id: 'app-claude', name: 'Claude Code', listSlug: 'coding', requests: 168, tokens: 485000, paidUsd: 1.33, savedUsd: 4.10 },
        { id: 'app-hermes', name: 'Hermes Agent', listSlug: 'general', requests: 215, tokens: 430000, paidUsd: 0.62, savedUsd: 3.95 },
        { id: 'app-comfy', name: 'ComfyUI / OpenDesign', listSlug: 'design', requests: 89, tokens: 158000, paidUsd: 0.00, savedUsd: 2.20 }
      ],
      filters: {
        providerReq: 'all', providerSearch: '', expandAllTraps: false,
        modelSearch: '', modelBilling: 'all', modelPrivacyOnly: false, modelCaps: [],
        analyticsRange: 'month', analyticsSubTab: 'keys', analyticsBilling: 'all'
      },
      ledger: {
        // Demo rows shown without Tauri; replaced by real data via query_ledger.
        rows: [
          { id: 3, timestamp_utc: '2026-01-15 14:32:07', profile_slug: 'coding', app_id: 'OpenCode', provider_id: 'p-groq', key_id: 'k-groq-1', billing_tag: 'free', remote_model_id: 'gpt-oss-120b', prompt_tokens: 1240, completion_tokens: 862, computed_cost_usd: 0, estimated_saved_usd: 0.0021, latency_ms: 190, http_status: 200, failover_triggered: false },
          { id: 2, timestamp_utc: '2026-01-15 14:31:44', profile_slug: 'coding', app_id: 'OpenCode', provider_id: 'p-google', key_id: 'k-gemini-1', billing_tag: 'free', remote_model_id: 'gemini-3.8-flash', prompt_tokens: 980, completion_tokens: 610, computed_cost_usd: 0, estimated_saved_usd: 0.0016, latency_ms: 420, http_status: 429, failover_triggered: true },
          { id: 1, timestamp_utc: '2026-01-15 14:30:59', profile_slug: 'coding', app_id: 'Claude Code', provider_id: 'p-openai-paid', key_id: 'k-openai-dev-1', billing_tag: 'paid', remote_model_id: 'gpt-5.4-codex', prompt_tokens: 2100, completion_tokens: 1450, computed_cost_usd: 0.0196, estimated_saved_usd: 0, latency_ms: 480, http_status: 200, failover_triggered: false }
        ],
        total: 128, page: 1, pageSize: 25, loaded: false,
        model: '', errorsOnly: false, from: '', to: ''
      },
      expandedProviders: {},
      expandedBadges: {},
      pendingConfirm: null,
      undoSnapshot: null
    };

    let state = INITIAL_STATE;
    (function hydrateSavedState() {
      try {
        const raw = localStorage.getItem('ai_router_state_v3');
        if (!raw) return;
        const saved = JSON.parse(raw);
        if (saved && Array.isArray(saved.providers) && saved.providers.length) state.providers = saved.providers;
        if (saved && Array.isArray(saved.keys)) state.keys = saved.keys;
        if (saved && Array.isArray(saved.lists)) state.lists = saved.lists;
        if (saved && Array.isArray(saved.aliases)) state.aliases = saved.aliases;
        if (saved && saved.selectedListId) state.selectedListId = saved.selectedListId;
      } catch (e) {}
    })();
    function persistState() {
      try {
        localStorage.setItem('ai_router_state_v3', JSON.stringify({
          providers: state.providers,
          keys: state.keys,
          lists: state.lists,
          aliases: state.aliases,
          selectedListId: state.selectedListId
        }));
      } catch (e) {}
    }
    try {
      const saved = localStorage.getItem('ai_router_obsidian_theme');
      if (saved === 'light' || saved === 'dark') state.theme = saved;
    } catch (e) {}

    let charts = { bar: null, doughnut: null };

    const getProvider = (id) => state.providers.find(p => p.id === id);
    const getKey = (id) => state.keys.find(k => k.id === id);
    const getKeysForProvider = (pid) => state.keys.filter(k => k.providerId === pid);
    const getModelObj = (pid, mid) => { const p = getProvider(pid); return p ? p.models.find(m => m.id === mid) : null; };
    const formatNum = (n) => Number(n || 0).toLocaleString('en-US');
    const formatUsd = (n) => '$' + Number(n || 0).toFixed(2);
    const escapeHtml = (s) => String(s || '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

    function getKeyUsagePct(k) {
      if (!k) return 0;
      if (k.billingType === 'paid' && k.monthlyBudgetUsd > 0) return Math.min(100, Math.round((k.spentUsd / k.monthlyBudgetUsd) * 100));
      if (!k.rpdLimit || k.rpdLimit <= 0) return 0;
      return Math.min(100, Math.round((k.usedRpd / k.rpdLimit) * 100));
    }

    function showToast(msg, canUndo = false) {
      const stack = document.getElementById('toastStack');
      const el = document.createElement('div');
      el.className = 'toast';
      el.innerHTML = `<span>${escapeHtml(msg)}</span>${canUndo ? '<button class="btn btn-xs btn-primary" data-undo="1">تراجع</button>' : ''}`;
      if (canUndo) {
        el.querySelector('[data-undo]').addEventListener('click', () => {
          if (state.undoSnapshot) {
            Object.assign(state, state.undoSnapshot);
            state.undoSnapshot = null;
            el.remove();
            renderAll();
            showToast('تم التراجع واستعادة الحالة السابقة');
          }
        });
      }
      stack.appendChild(el);
      setTimeout(() => { if (el.parentNode) el.remove(); }, 4600);
    }

    function takeUndoSnapshot() {
      state.undoSnapshot = {
        providers: JSON.parse(JSON.stringify(state.providers)),
        keys: JSON.parse(JSON.stringify(state.keys)),
        lists: JSON.parse(JSON.stringify(state.lists)),
        selectedListId: state.selectedListId
      };
    }

    /* =========================================================================
       MASTER RENDER PIPELINE
       ========================================================================= */
    function renderAll() {
      document.documentElement.setAttribute('data-theme', state.theme);
      const tBtn = document.getElementById('btnToggleTheme');
      if (tBtn) {
        tBtn.innerHTML = `<i data-lucide="${state.theme === 'dark' ? 'sun' : 'moon'}" width="16" height="16"></i>`;
        tBtn.title = state.theme === 'dark' ? 'التبديل للوضع الفاتح' : 'التبديل للوضع الداكن';
      }

      const listsCnt = state.lists.length;
      const modelsCnt = state.keys.reduce((a, k) => a + (getProvider(k.providerId)?.models.length || 0), 0);
      const provsCnt = state.providers.length;

      ['badgeListsCount', 'mBadgeLists'].forEach(id => { const n = document.getElementById(id); if (n) n.textContent = listsCnt; });
      ['badgeModelsCount', 'mBadgeModels'].forEach(id => { const n = document.getElementById(id); if (n) n.textContent = modelsCnt; });
      ['badgeProvidersCount', 'mBadgeProviders'].forEach(id => { const n = document.getElementById(id); if (n) n.textContent = provsCnt; });

      document.querySelectorAll('.rail-item').forEach(btn => {
        btn.setAttribute('aria-selected', btn.dataset.tab === state.activeTab ? 'true' : 'false');
      });
      document.querySelectorAll('.view-section').forEach(sec => {
        sec.classList.toggle('hidden', sec.id !== 'view-' + state.activeTab);
      });

      if (state.activeTab === 'home') renderHome();
      if (state.activeTab === 'lists') renderLists();
      if (state.activeTab === 'models') renderModels();
      if (state.activeTab === 'providers') renderProviders();
      if (state.activeTab === 'analytics') renderAnalytics();
      if (state.activeTab === 'connect') renderConnect();

      renderFloatingWidget();
      persistState();
      if (window.lucide) lucide.createIcons();
    }

    /* =========================================================================
       1. SANA NOIR EDITORIAL HOME + BENTO WORKSPACE STAGE
       ========================================================================= */
    function renderHome() {
      const el = document.getElementById('view-home');
      const freeKeys = state.keys.filter(k => k.billingType === 'free');
      const paidKeys = state.keys.filter(k => k.billingType === 'paid');
      const totalReq = state.keys.reduce((a, k) => a + k.usedRpd, 0);
      const totalTok = state.keys.reduce((a, k) => a + k.usedTokens, 0);
      const totalPaidUsd = paidKeys.reduce((a, k) => a + k.spentUsd, 0);
      const totalSavedUsd = state.connectedApps.reduce((a, x) => a + x.savedUsd, 0);
      const freeProvCount = state.providers.filter(p => p.billingMode === 'free').length;

      // Primary Hero List (rendered in the Iconic Electric Acid-Lime Card)
      const primaryList = state.lists[0];
      const pEntry = primaryList ? (primaryList.items[primaryList.activeIndex] || primaryList.items[0]) : null;
      const pKey = pEntry ? getKey(pEntry.keyId) : null;
      const pProv = pEntry ? getProvider(pEntry.providerId) : null;
      const pModel = pEntry ? getModelObj(pEntry.providerId, pEntry.modelId) : null;
      const pPct = getKeyUsagePct(pKey);

      // Secondary Lists (Card 2)
      const secondaryLists = state.lists.slice(1, 3);
      const secondaryListsHtml = secondaryLists.length ? secondaryLists.map(l => {
        const e = l.items[l.activeIndex] || l.items[0];
        const k = e ? getKey(e.keyId) : null;
        const m = e ? getModelObj(e.providerId, e.modelId) : null;
        const pct = getKeyUsagePct(k);
        return `
          <div class="key-item" style="background:var(--bg-rail);">
            <div style="min-width:0;">
              <div class="text-sm font-bold" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${escapeHtml(l.name)}</div>
              <div class="text-xs text-muted">${escapeHtml(m?.name || 'قائمة فارغة')} · <span class="mono">${pct}%</span></div>
            </div>
            <button class="btn btn-xs" data-action="failover-list" data-list-id="${escapeHtml(l.id)}" title="التبديل للنموذج التالي">
              <i data-lucide="skip-forward" width="12" height="12"></i>
            </button>
          </div>
        `;
      }).join('') : `<div class="text-xs text-muted">أضف قائمة ذكية ثانية لتوزيع المهام تلقائياً.</div>`;

      // Provider Knowledge Rows (Card 3 — echoing Sana's Assistant Knowledge panel)
      const reqColors = { no_card: '#3ECF8E', card_required: '#38BDF8', custom_terms: '#F59E0B', geo_restricted: '#FB7185' };
      const knowledgeRowsHtml = ['no_card', 'card_required', 'custom_terms', 'geo_restricted'].map(rt => {
        const count = state.providers.filter(p => p.reqType === rt).length;
        const meta = REQ_TYPES[rt];
        return `
          <button class="knowledge-row" data-action="filter-providers-req" data-req="${rt}">
            <span class="flex-row" style="gap:9px;">
              <span class="k-dot" style="background:${reqColors[rt]};"></span>
              <span class="text-xs font-bold">${meta.label}</span>
            </span>
            <span class="mono text-xs text-muted">${count} مزوّد</span>
          </button>
        `;
      }).join('');

      // Recent Active Keys (Card 5)
      const recentKeysHtml = state.keys.slice(0, 3).map(k => {
        const pr = getProvider(k.providerId);
        const isPaid = k.billingType === 'paid';
        return `
          <div class="key-item" style="padding:8px 10px;">
            <div style="min-width:0;">
              <div class="text-xs font-bold" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${escapeHtml(k.name)}</div>
              <div class="text-xs text-muted">${escapeHtml(pr?.name || '')} · <span class="mono">${k.latencyMs}ms</span></div>
            </div>
            <span class="badge ${isPaid ? 'badge-paid' : 'badge-free'}">${isPaid ? 'مدفوع' : 'مجاني'}</span>
          </div>
        `;
      }).join('');

      el.innerHTML = `
        <!-- EDITORIAL HERO -->
        <section class="sana-hero">
          <div class="sana-eyebrow">
            <span class="pulse-dot"></span>
            <span>${t('ضمان $0.00 للمفاتيح المجانية · يعمل محلياً على جهازك', 'Free keys guaranteed at $0.00 · runs locally on your machine')}</span>
          </div>
          <h1 class="sana-hero-title">${t('موجّه ذكاء محلي <em>لكل</em> تطبيقاتك', 'A local AI router <em>for all</em> your apps')}</h1>
          <p class="sana-hero-sub">
            منصة واحدة تجمع ${freeProvCount} مزوّداً مجانياً ومزوّديك المدفوعين في بوابة محلية فائقة السرعة، مع تبديل تلقائي وفحص حي للنماذج في ثوانٍ.
          </p>
          <div class="sana-hero-cta">
            <button class="btn btn-primary" data-action="open-onboarding">
              <span>${t('ابدأ في 60 ثانية', 'Start in 60 seconds')}</span>
              <i data-lucide="arrow-left" width="15" height="15"></i>
            </button>
            <button class="btn" data-action="open-add-key-any">
              <span>إضافة مفتاح API</span>
            </button>
          </div>
        </section>

        <!-- MONOCHROME PROVIDER TRUST STRIP -->
        <div class="trust-strip" aria-label="أبرز المزوّدين المدعومين">
          <span>Google Gemini</span>
          <span>Groq</span>
          <span>OpenRouter</span>
          <span>Cerebras</span>
          <span>DeepSeek</span>
          <span>Mistral</span>
          <span>NVIDIA NIM</span>
        </div>

        <!-- SANA BENTO WORKSPACE STAGE -->
        <div class="workspace-stage">
          <div class="stage-topbar">
            <div class="stage-tabs">
              <span class="stage-tab-pill active"><span class="pulse-dot"></span>مساحة العمل النشطة</span>
              <span class="stage-tab-pill"><span class="mono">${state.keys.length}</span> مفاتيح مربوطة</span>
              <span class="stage-tab-pill"><span class="mono">${formatNum(totalReq)}</span> طلب اليوم</span>
              <span class="stage-tab-pill"><span class="mono">${formatNum(Math.round(totalTok / 1000))}K</span> توكن</span>
            </div>
            <button class="btn btn-xs" data-action="copy-text" data-text="${escapeHtml(activeProxyBaseUrl)}">
              <span class="mono">${escapeHtml(activeProxyBaseUrl)}</span>
              <i data-lucide="copy" width="12" height="12"></i>
            </button>
          </div>

          <!-- 3x2 ASYMMETRIC SANA BENTO GRID -->
          <div class="sana-bento-grid">
            <!-- CARD 1: ICONIC ELECTRIC ACID-LIME FOCAL CARD -->
            <div class="lime-hero-card">
              <div class="stack-xs">
                <div class="flex-between">
                  <span class="lime-kicker"><i data-lucide="sparkles" width="13" height="13"></i>السلسلة النشطة الآن</span>
                  <span class="mono text-xs font-bold">${primaryList ? `#${primaryList.activeIndex + 1}/${primaryList.items.length}` : '0/0'}</span>
                </div>
                <div class="lime-title">${escapeHtml(primaryList ? primaryList.name : 'أنشئ أول قائمة ذكية')}</div>
                <div class="lime-sub">
                  ${pModel && pProv ? `${escapeHtml(pModel.name)} · ${escapeHtml(pProv.name)}` : 'رتّب نماذجك المجانية للتبديل التلقائي دون توقف'}
                </div>
              </div>
              <div class="stack-sm">
                <div>
                  <div class="flex-between text-xs font-bold" style="margin-bottom:5px;opacity:0.8;">
                    <span>استهلاك المفتاح النشط</span>
                    <span class="mono">${pPct}% · $0.00</span>
                  </div>
                  <div class="lime-track"><div class="lime-fill" style="width:${pPct}%"></div></div>
                </div>
                <div class="flex-row" style="gap:8px;">
                  ${primaryList ? `
                    <button class="lime-btn-dark" style="flex:1;" data-action="failover-list" data-list-id="${escapeHtml(primaryList.id)}">
                      <i data-lucide="skip-forward" width="13" height="13"></i> التبديل للتالي
                    </button>
                    <button class="lime-btn-outline" data-action="open-list" data-list-id="${escapeHtml(primaryList.id)}">تخصيص</button>
                  ` : `
                    <button class="lime-btn-dark" style="flex:1;" data-action="open-list-modal">إنشاء قائمة</button>
                  `}
                </div>
              </div>
            </div>

            <!-- CARD 2: SECONDARY ACTIVE LISTS -->
            <div class="bento-card">
              <div class="bento-kicker">
                <span>قوائمك الذكية الأخرى</span>
                <button class="btn btn-ghost btn-xs" data-action="go-tab" data-target="lists">إدارة الكل</button>
              </div>
              <div class="bento-title">تبديل فوري متعدد المفاتيح</div>
              <div class="stack-xs">${secondaryListsHtml}</div>
            </div>

            <!-- CARD 3: PROVIDER KNOWLEDGE PANEL -->
            <div class="bento-card">
              <div class="bento-kicker">
                <span>دليل مزوّدي الخدمة (${state.providers.length})</span>
                <button class="btn btn-ghost btn-icon-sm" data-action="go-tab" data-target="providers" title="تصفح كل المزوّدين">
                  <i data-lucide="search" width="13" height="13"></i>
                </button>
              </div>
              <div class="stack-xs">${knowledgeRowsHtml}</div>
            </div>

            <!-- CARD 4: ZERO-CHARGE GUARD & SAVINGS -->
            <div class="bento-card">
              <div class="bento-kicker">
                <span>حماية الإنفاق والميزانية</span>
                <span class="badge badge-free">$0.00 للمجاني</span>
              </div>
              <div>
                <div class="text-xs text-muted">التوفير التلقائي المحقق</div>
                <div class="metric-val" style="color:var(--free-text);margin-top:2px;">${formatUsd(totalSavedUsd)}</div>
              </div>
              <div class="flex-between" style="padding-top:8px;border-top:1px solid var(--border-hairline);">
                <div class="text-xs text-sec">المدفوع: <strong class="mono" style="color:var(--paid-text);">${formatUsd(totalPaidUsd)}</strong></div>
                <button class="btn btn-xs btn-ghost" data-action="go-tab" data-target="analytics">التحليلات <i data-lucide="arrow-left" width="12" height="12"></i></button>
              </div>
            </div>

            <!-- CARD 5: CONNECTED KEYS & LATENCY -->
            <div class="bento-card">
              <div class="bento-kicker">
                <span>المفاتيح النشطة (${freeKeys.length} مجاني · ${paidKeys.length} مدفوع)</span>
                <button class="btn btn-ghost btn-xs" data-action="open-add-key-any">+ مفتاح</button>
              </div>
              <div class="stack-xs">${recentKeysHtml}</div>
            </div>

            <!-- CARD 6: AVAILABLE QUICK ACTIONS (2-COL PILLS) -->
            <div class="bento-card">
              <div class="bento-kicker">
                <span>إجراءات سريعة متاحة</span>
                <span class="kbd">Ctrl K</span>
              </div>
              <div class="task-pills-grid">
                <button class="task-pill-btn" data-action="open-onboarding"><i data-lucide="sparkles" width="14" height="14" style="color:var(--lime)"></i><span>معالج 60 ثانية</span></button>
                <button class="task-pill-btn" data-action="open-list-modal"><i data-lucide="list-plus" width="14" height="14"></i><span>قائمة جديدة</span></button>
                <button class="task-pill-btn" data-action="toggle-hud"><i data-lucide="panel-bottom-open" width="14" height="14"></i><span>شريط المتابعة</span></button>
                <button class="task-pill-btn" data-action="open-backup-modal"><i data-lucide="file-json-2" width="14" height="14"></i><span>نسخ JSON</span></button>
                <button class="task-pill-btn" data-action="go-tab" data-target="connect"><i data-lucide="plug-zap" width="14" height="14"></i><span>ربط التطبيقات</span></button>
                <button class="task-pill-btn" data-action="go-tab" data-target="models"><i data-lucide="cpu" width="14" height="14"></i><span>مكتبة النماذج</span></button>
              </div>
            </div>
          </div>

          <!-- FLOATING BOTTOM COMMAND / LIVE-TEST DOCK -->
          <div class="stage-dock" id="stageCommandDock" role="button" tabindex="0" aria-label="افتح البحث السريع والأوامر">
            <div class="flex-row" style="gap:10px;color:var(--ink-muted);font-size:13.5px;">
              <i data-lucide="terminal" width="16" height="16"></i>
              <span>ابحث في ${state.providers.length} مزوّداً، أضف مفتاحاً، أو تحكم في قوائمك...</span>
            </div>
            <div class="flex-row" style="gap:8px;">
              <span class="kbd">Ctrl K</span>
              <button type="button" class="stage-dock-send" id="stageQuickSimBtn" title="تشغيل تجربة حية فورية" aria-label="تشغيل تجربة حية فورية">
                <i data-lucide="arrow-up" width="16" height="16"></i>
              </button>
            </div>
          </div>
        </div>
      `;

      const dock = document.getElementById('stageCommandDock');
      if (dock) {
        dock.addEventListener('click', (e) => {
          if (e.target.closest('#stageQuickSimBtn')) { e.stopPropagation(); simulateBurst(); return; }
          openCommandPalette();
        });
        dock.addEventListener('keydown', (e) => {
          if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); openCommandPalette(); }
        });
      }
    }

    /* =========================================================================
       2. ROUTING LISTS (قوائمي — FULL CRUD + MULTI-KEY DUPLICATE MODELS)
       ========================================================================= */
    function renderLists() {
      const el = document.getElementById('view-lists');
      if (!state.lists.find(l => l.id === state.selectedListId) && state.lists.length) state.selectedListId = state.lists[0].id;
      const current = state.lists.find(l => l.id === state.selectedListId);

      const sidebarHtml = state.lists.map(l => `
        <button class="list-pill-card ${current && l.id === current.id ? 'active' : ''}" data-action="select-list" data-list-id="${escapeHtml(l.id)}">
          <div class="flex-between" style="width:100%;">
            <span class="font-bold text-sm">${escapeHtml(l.name)}</span>
            <span class="badge badge-neutral mono">${l.items.length}</span>
          </div>
          <div class="text-xs text-muted mono">/${escapeHtml(l.slug)}</div>
        </button>
      `).join('');

      let detailHtml = `<div class="surface text-muted">أنشئ قائمتك الأولى لتخصيص ترتيب النماذج والمفاتيح.</div>`;
      if (current) {
        const confirmDel = state.pendingConfirm && state.pendingConfirm.type === 'delete-list' && state.pendingConfirm.id === current.id;
        const nodesHtml = current.items.length ? current.items.map((item, idx) => {
          const p = getProvider(item.providerId);
          const k = getKey(item.keyId);
          const m = getModelObj(item.providerId, item.modelId);
          const isActive = idx === current.activeIndex;
          const pct = getKeyUsagePct(k);
          const isPaid = k && k.billingType === 'paid';
          const barClass = isPaid ? 'paid' : (pct >= 85 ? 'danger' : pct >= 65 ? 'warn' : '');

          return `
            <div class="chain-node ${isActive ? 'is-active' : ''} ${isPaid ? 'is-paid' : ''}">
              <div class="flex-row" style="flex:1;min-width:230px;gap:12px;">
                <div class="rank-box mono">${idx + 1}</div>
                <div style="flex:1;">
                  <div class="flex-row" style="gap:6px;">
                    <span class="font-bold text-sm">${m ? escapeHtml(m.name) : escapeHtml(item.modelId)}</span>
                    ${isActive ? '<span class="badge badge-free">يعمل الآن</span>' : ''}
                    ${k ? `<span class="badge ${isPaid ? 'badge-paid' : 'badge-free'}">${isPaid ? 'مدفوع' : 'مجاني'}</span>` : ''}
                  </div>
                  <div class="text-xs text-sec" style="margin-top:2px;">
                    المزود: <strong>${p ? escapeHtml(p.name) : 'محذوف'}</strong> · المفتاح: <strong>${k ? escapeHtml(k.name) : 'محذوف'}</strong> · <span class="mono">${pct}%</span>
                  </div>
                  ${k ? `<div class="progress-track" style="margin-top:6px;max-width:260px;"><div class="progress-fill ${barClass}" style="width:${pct}%"></div></div>` : ''}
                </div>
              </div>
              <div class="flex-row" style="gap:5px;">
                <button class="btn btn-icon-sm" title="تفعيل هذا الترتيب" data-action="set-active-step" data-list-id="${escapeHtml(current.id)}" data-idx="${idx}"><i data-lucide="play" width="13" height="13"></i></button>
                <button class="btn btn-icon-sm" title="لأعلى" ${idx === 0 ? 'disabled' : ''} data-action="move-step" data-list-id="${escapeHtml(current.id)}" data-idx="${idx}" data-dir="-1"><i data-lucide="arrow-up" width="13" height="13"></i></button>
                <button class="btn btn-icon-sm" title="لأسفل" ${idx === current.items.length - 1 ? 'disabled' : ''} data-action="move-step" data-list-id="${escapeHtml(current.id)}" data-idx="${idx}" data-dir="1"><i data-lucide="arrow-down" width="13" height="13"></i></button>
                <button class="btn btn-icon-sm btn-danger" title="إزالة" data-action="remove-step" data-list-id="${escapeHtml(current.id)}" data-uid="${escapeHtml(item.uid)}"><i data-lucide="trash-2" width="13" height="13"></i></button>
              </div>
            </div>
          `;
        }).join('') : `<div class="trap-strip">هذه القائمة فارغة حالياً. اضغط «إضافة نموذج ومفتاح» لبدء بناء السلسلة.</div>`;

        detailHtml = `
          <div class="surface stack-md">
            <div class="flex-between">
              <div>
                <div class="flex-row"><h2 style="font-size:18px;font-weight:700;">${escapeHtml(current.name)}</h2><span class="badge badge-accent mono">/${escapeHtml(current.slug)}</span></div>
                <p class="text-sm text-sec" style="margin-top:3px;">${escapeHtml(current.desc || 'قائمة توجيه مخصصة')}</p>
              </div>
              <div class="flex-row">
                <button class="btn btn-sm" data-action="open-list-modal" data-list-id="${escapeHtml(current.id)}"><i data-lucide="pencil" width="13" height="13"></i> تعديل</button>
                <button class="btn btn-sm" data-action="duplicate-list" data-list-id="${escapeHtml(current.id)}"><i data-lucide="copy" width="13" height="13"></i> تكرار</button>
                ${confirmDel ? `<span class="inline-confirm"><span>حذف؟</span><button class="btn btn-xs btn-danger" data-action="confirm-delete-list" data-list-id="${escapeHtml(current.id)}">نعم</button><button class="btn btn-xs" data-action="cancel-confirm">لا</button></span>` : `<button class="btn btn-sm btn-danger" data-action="ask-delete-list" data-list-id="${escapeHtml(current.id)}"><i data-lucide="trash-2" width="13" height="13"></i> حذف</button>`}
              </div>
            </div>

            <div class="flex-between" style="background:var(--bg-rail);border:1px solid var(--border-hairline);padding:10px 13px;border-radius:var(--r-md);">
              <div class="flex-row">
                <span class="text-xs font-bold text-muted">القدرات المطلوبة (انقر للتعديل):</span>
                ${Object.entries(CAPABILITIES).map(([ck, cv]) => `<button type="button" class="chip" style="padding:3px 10px;font-size:11px;" aria-pressed="${(current.requiredCaps || []).includes(ck)}" data-action="toggle-list-cap" data-list-id="${escapeHtml(current.id)}" data-cap="${ck}" title="تبديل اشتراط «${cv.label}» لهذه القائمة"><i data-lucide="${cv.icon}" width="11" height="11"></i><span>${cv.label}</span></button>`).join('')}
              </div>
              <label class="flex-row text-xs text-sec" style="cursor:pointer;">
                <input type="checkbox" ${current.noConsecutiveProvider ? 'checked' : ''} data-action="toggle-list-diversity" data-list-id="${escapeHtml(current.id)}" />
                <span>منع تكرار نفس المزود متتالياً</span>
              </label>
            </div>

            <div class="flex-between">
              <div class="text-sm font-bold">سلسلة التبديل التلقائي (يمكن تكرار نفس النموذج عبر عدة مفاتيح أو مزودين)</div>
              <div class="flex-row">
                <button class="btn btn-sm btn-free" data-action="failover-list" data-list-id="${escapeHtml(current.id)}"><i data-lucide="refresh-cw" width="13" height="13"></i> محاكاة التبديل</button>
                <button class="btn btn-sm btn-primary" data-action="open-add-step-modal" data-list-id="${escapeHtml(current.id)}"><i data-lucide="plus" width="13" height="13"></i> إضافة نموذج ومفتاح</button>
              </div>
            </div>
            <div class="stack-sm">${nodesHtml}</div>
          </div>
        `;
      }

      const aliasesHtml = state.aliases.length ? `
        <div class="table-wrap"><table><thead><tr><th>الاسم المستعار</th><th>يحيل إلى القائمة</th><th></th></tr></thead><tbody>
          ${state.aliases.map(a => {
            const target = state.lists.find(l => l.slug === a.targetSlug);
            return `<tr>
              <td><span class="badge badge-accent mono">${escapeHtml(a.alias)}</span></td>
              <td>${target ? `${escapeHtml(target.name)} <span class="text-muted mono">/${escapeHtml(a.targetSlug)}</span>` : `<span class="text-muted">/${escapeHtml(a.targetSlug)} (محذوفة)</span>`}</td>
              <td style="text-align:left;"><button class="btn btn-sm btn-ghost" data-action="delete-alias" data-alias="${escapeHtml(a.alias)}"><i data-lucide="trash-2" width="13" height="13"></i> حذف</button></td>
            </tr>`;
          }).join('')}
        </tbody></table></div>
      ` : `<div class="text-muted text-sm" style="padding:8px 2px;">لا توجد أسماء مستعارة بعد — أنشئ واحداً ليستدعي تطبيقك البروكسي به ويوجَّه عبر قائمة كاملة.</div>`;

      el.innerHTML = `
        <div class="page-head">
          <div>
            <h1 class="page-title">${t('قوائمي الذكية', 'My Smart Lists')}</h1>
            <p class="page-sub">${t('خصّص قوائمك بالكامل مع تحديد المزود والمفتاح لكل نموذج، وإعادة الترتيب والحذف مع إمكانية التراجع.', 'Fully customize your lists: pick provider and key per model, reorder, delete, undo.')}</p>
          </div>
          <button class="btn btn-primary" data-action="open-list-modal"><i data-lucide="plus" width="15" height="15"></i> إنشاء قائمة جديدة</button>
        </div>
        <div class="lists-split">
          <div class="stack-sm">${sidebarHtml}</div>
          <div>${detailHtml}</div>
        </div>
        <div class="surface stack-sm" style="margin-top:18px;">
          <div class="flex-between" style="flex-wrap:wrap;gap:10px;">
            <div>
              <div class="font-bold text-sm">الأسماء المستعارة للنماذج</div>
              <div class="text-xs text-muted">اربط اسماً ثابتاً (مثل gpt-4o) بقائمة كاملة — يستقبل البروكسي الطلب بهذا الاسم ويمرره عبر قائمتك مع الفيلوفير والحمايات.</div>
            </div>
            <button class="btn btn-sm btn-primary" data-action="open-alias-modal"><i data-lucide="plus" width="13" height="13"></i> اسم مستعار جديد</button>
          </div>
          ${aliasesHtml}
        </div>
      `;
    }

    /* =========================================================================
       3. MODEL LIBRARY (مكتبة النماذج)
       ========================================================================= */
    function renderModels() {
      const el = document.getElementById('view-models');
      const f = state.filters;
      let items = [];
      state.keys.forEach(k => {
        const p = getProvider(k.providerId);
        if (!p) return;
        p.models.forEach(m => items.push({ key: k, provider: p, model: m, uid: `${k.id}::${m.id}` }));
      });
      if (f.modelBilling !== 'all') items = items.filter(x => x.key.billingType === f.modelBilling);
      if (f.modelPrivacyOnly) items = items.filter(x => x.provider.privacyNoTrain);
      if (f.modelCaps.length) items = items.filter(x => f.modelCaps.every(c => x.model.caps.includes(c)));
      if (f.modelSearch.trim()) {
        const q = f.modelSearch.trim().toLowerCase();
        items = items.filter(x => x.model.name.toLowerCase().includes(q) || x.provider.name.toLowerCase().includes(q) || x.key.name.toLowerCase().includes(q));
      }

      el.innerHTML = `
        <div class="page-head">
          <div>
            <h1 class="page-title">${t('مكتبة النماذج وقدراتها', 'Model Library & Capabilities')}</h1>
            <p class="page-sub">${t('يظهر اسم المفتاح ووسمه (مجاني/مدفوع) بجانب كل نموذج مع فلترة فورية حسب القدرات والخصوصية.', 'Key name and tier (free/paid) shown beside each model with instant capability and privacy filters.')}</p>
          </div>
        </div>
        <div class="surface stack-sm" style="margin-bottom:16px;">
          <div class="flex-row">
            <div class="search-wrap">
              <i data-lucide="search" width="15" height="15"></i>
              <input class="input" id="inputModelSearch" placeholder="ابحث باسم النموذج أو المزود أو المفتاح..." value="${escapeHtml(f.modelSearch)}" />
            </div>
            <div class="chip-group">
              <button class="chip" aria-pressed="${f.modelBilling === 'all'}" data-action="filter-model-billing" data-val="all">الكل</button>
              <button class="chip" aria-pressed="${f.modelBilling === 'free'}" data-action="filter-model-billing" data-val="free">مجاني فقط</button>
              <button class="chip" aria-pressed="${f.modelBilling === 'paid'}" data-action="filter-model-billing" data-val="paid">مدفوع فقط</button>
              <button class="chip" aria-pressed="${f.modelPrivacyOnly}" data-action="toggle-model-privacy">بلا تدريب</button>
            </div>
          </div>
          <div class="chip-group">
            ${Object.entries(CAPABILITIES).map(([ck, cv]) => `<button class="chip" aria-pressed="${f.modelCaps.includes(ck)}" data-action="toggle-model-cap" data-cap="${ck}"><i data-lucide="${cv.icon}" width="13" height="13"></i><span>${cv.label}</span></button>`).join('')}
          </div>
        </div>
        <div class="grid-3">
          ${items.length ? items.map(({ key: k, provider: p, model: m, uid }) => {
            const exp = !!state.expandedBadges[uid];
            const vis = exp ? m.caps : m.caps.slice(0, 3);
            const rem = m.caps.length - vis.length;
            const pct = getKeyUsagePct(k);
            return `
              <div class="surface surface-interactive stack-sm">
                <div class="flex-between">
                  <div class="font-bold text-sm">${escapeHtml(m.name)}</div>
                  <span class="badge ${k.billingType === 'free' ? 'badge-free' : 'badge-paid'}">${k.billingType === 'free' ? 'مجاني' : 'مدفوع'}</span>
                </div>
                <div class="text-xs text-sec">
                  <div>${escapeHtml(p.name)}</div>
                  <div class="text-muted">المفتاح: <strong style="color:var(--ink-primary)">${escapeHtml(k.name)}</strong> · <span class="mono">${escapeHtml(m.ctx)}</span></div>
                </div>
                <div class="chip-group">
                  ${vis.map(c => `<span class="badge badge-neutral">${CAPABILITIES[c]?.label || c}</span>`).join('')}
                  ${rem > 0 ? `<button class="btn btn-xs" data-action="expand-caps" data-uid="${escapeHtml(uid)}">+${rem}</button>` : ''}
                </div>
                <div class="flex-between" style="padding-top:4px;">
                  <span class="text-xs text-muted">الاستهلاك <strong class="mono">${pct}%</strong></span>
                  <button class="btn btn-xs btn-primary" data-action="quick-add-to-list" data-provider-id="${escapeHtml(p.id)}" data-key-id="${escapeHtml(k.id)}" data-model-id="${escapeHtml(m.id)}"><i data-lucide="plus" width="12" height="12"></i> أضف لقائمة</button>
                </div>
              </div>
            `;
          }).join('') : `<div class="surface text-muted">لا توجد نماذج مطابقة للفلترة الحالية.</div>`}
        </div>
      `;
      const inp = document.getElementById('inputModelSearch');
      if (inp) inp.addEventListener('input', e => { state.filters.modelSearch = e.target.value; renderModels(); if (window.lucide) lucide.createIcons(); const n = document.getElementById('inputModelSearch'); if (n) { n.focus(); n.setSelectionRange(n.value.length, n.value.length); } });
    }

    /* =========================================================================
       4. PROVIDERS & KEYS (44 FREE + PAID + OPERABLE TRAPS DISCLOSURE)
       ========================================================================= */
    function renderProviders() {
      const el = document.getElementById('view-providers');
      const f = state.filters;
      let list = state.providers.slice();
      if (f.providerReq !== 'all') {
        list = f.providerReq === 'multi_prohibited' ? list.filter(p => p.multiKeyPolicy === 'prohibited') : list.filter(p => p.reqType === f.providerReq);
      }
      if (f.providerSearch.trim()) {
        const q = f.providerSearch.trim().toLowerCase();
        list = list.filter(p => p.name.toLowerCase().includes(q) || p.quotaSummary.toLowerCase().includes(q) || p.reqDetails.toLowerCase().includes(q) || p.traps.some(t => t.toLowerCase().includes(q)));
      }

      el.innerHTML = `
        <div class="page-head">
          <div>
            <h1 class="page-title">${t(`مزوّدو الخدمة والمفاتيح (${state.providers.length} مزوّداً)`, `Providers & Keys (${state.providers.length})`)}</h1>
            <p class="page-sub">${t('روابط مباشرة وإرشادات واضحة لكل مزوّد، مع توضيح كيفية ضمان الاستخدام المجاني ($0.00) وأهم التنبيهات قبل التفعيل.', 'Direct links and clear guidance per provider, with $0.00 free-tier guarantees and pre-activation warnings.')}</p>
          </div>
          <div class="flex-row">
            <button class="btn btn-sm" data-action="toggle-expand-all-traps">
              <i data-lucide="eye" width="14" height="14"></i> ${f.expandAllTraps ? 'إخفاء التنبيهات' : 'عرض كل التنبيهات'}
            </button>
            <button class="btn btn-sm btn-paid" data-action="open-add-provider" data-mode="paid"><i data-lucide="wallet" width="14" height="14"></i> إضافة مزود مدفوع</button>
            <button class="btn btn-sm btn-primary" data-action="open-add-provider" data-mode="free"><i data-lucide="plus" width="14" height="14"></i> إضافة مزوّد</button>
          </div>
        </div>

        <div class="surface stack-sm" style="margin-bottom:16px;">
          <div class="search-wrap">
            <i data-lucide="search" width="15" height="15"></i>
            <input class="input" id="inputProviderSearch" placeholder="ابحث باسم المزوّد، طريقة التفعيل، أو التنبيهات..." value="${escapeHtml(f.providerSearch)}" />
          </div>
          <div class="chip-group">
            <button class="chip" aria-pressed="${f.providerReq === 'all'}" data-action="filter-providers-req" data-req="all">الكل (${state.providers.length})</button>
            <button class="chip" aria-pressed="${f.providerReq === 'no_card'}" data-action="filter-providers-req" data-req="no_card">مجاني بدون بطاقة (${state.providers.filter(p => p.reqType === 'no_card').length})</button>
            <button class="chip" aria-pressed="${f.providerReq === 'card_required'}" data-action="filter-providers-req" data-req="card_required">مجاني ببطاقة بلا خصم (${state.providers.filter(p => p.reqType === 'card_required').length})</button>
            <button class="chip" aria-pressed="${f.providerReq === 'custom_terms'}" data-action="filter-providers-req" data-req="custom_terms">بشروط خاصة (${state.providers.filter(p => p.reqType === 'custom_terms').length})</button>
            <button class="chip" aria-pressed="${f.providerReq === 'geo_restricted'}" data-action="filter-providers-req" data-req="geo_restricted">مناطق محددة (${state.providers.filter(p => p.reqType === 'geo_restricted').length})</button>
            <button class="chip" aria-pressed="${f.providerReq === 'paid'}" data-action="filter-providers-req" data-req="paid">مدفوع (${state.providers.filter(p => p.reqType === 'paid').length})</button>
            <button class="chip" aria-pressed="${f.providerReq === 'multi_prohibited'}" data-action="filter-providers-req" data-req="multi_prohibited">مفتاح واحد فقط (${state.providers.filter(p => p.multiKeyPolicy === 'prohibited').length})</button>
          </div>
        </div>

        <div class="grid-2">
          ${list.map(p => {
            const pKeys = getKeysForProvider(p.id);
            const reqMeta = REQ_TYPES[p.reqType] || REQ_TYPES.no_card;
            const isOpen = f.expandAllTraps || !!state.expandedProviders[p.id];
            const confirmDel = state.pendingConfirm && state.pendingConfirm.type === 'delete-provider' && state.pendingConfirm.id === p.id;

            return `
              <div class="provider-card ${pKeys.length ? 'has-keys' : ''} ${p.billingMode === 'paid' ? 'is-paid' : ''}">
                <div class="flex-between" style="align-items:flex-start;">
                  <div>
                    <div class="font-bold">${escapeHtml(p.name)}</div>
                    <div class="text-xs text-sec">${escapeHtml(p.quotaSummary)}</div>
                  </div>
                  <div class="flex-row" style="gap:5px;">
                    <span class="badge ${reqMeta.badge}"><i data-lucide="${reqMeta.icon}" width="11" height="11"></i> ${reqMeta.label}</span>
                    ${p.multiKeyPolicy === 'prohibited' ? `<span class="badge badge-danger" title="${escapeHtml(p.multiKeyNote)}"><i data-lucide="ban" width="11" height="11"></i> مفتاح واحد فقط</span>` : ''}
                    <button class="badge badge-neutral" style="cursor:pointer;" data-action="change-protocol" data-provider-id="${escapeHtml(p.id)}" title="بروتوكول الاتصال بالمنبع — انقر للتغيير"><i data-lucide="plug" width="11" height="11"></i> ${escapeHtml(PROTOCOL_LABELS[p.protocol || 'openai'] || 'OpenAI')}</button>
                  </div>
                </div>

                ${PROVIDER_LINKS[p.id] ? `
                  <div class="flex-between" style="background:var(--bg-rail);border:1px solid var(--border-hairline);border-radius:var(--r-sm);padding:8px 10px;gap:8px;">
                    <span class="text-xs text-sec" style="flex:1;"><strong style="color:var(--ink-primary);">البدء السريع:</strong> ${escapeHtml(PROVIDER_LINKS[p.id].step)}</span>
                    <a class="btn btn-xs btn-free" href="${PROVIDER_LINKS[p.id].url}" target="_blank" rel="noopener noreferrer" style="text-decoration:none;">
                      <span>الموقع والمفتاح</span>
                      <i data-lucide="external-link" width="11" height="11"></i>
                    </a>
                  </div>
                ` : ''}
                <button class="disclosure-btn" aria-expanded="${isOpen}" data-action="toggle-prov-details" data-provider-id="${escapeHtml(p.id)}">
                  <span class="flex-row" style="gap:6px;"><i data-lucide="shield-alert" width="14" height="14" style="color:var(--warn-text)"></i><span>دليل الاستخدام المجاني ($0.00) والتنبيهات (${p.traps.length})</span></span>
                  <i data-lucide="${isOpen ? 'chevron-up' : 'chevron-down'}" width="14" height="14"></i>
                </button>

                ${isOpen ? `
                  <div class="disclosure-body">
                    <div class="text-sec"><strong>المتطلبات والنطاق:</strong> ${escapeHtml(p.reqDetails)}</div>
                    <div class="safe-strip"><i data-lucide="shield-check" width="15" height="15" style="flex-shrink:0;margin-top:2px;"></i><span>${escapeHtml(p.safeProcedure)}</span></div>
                    ${p.traps.length ? `<div class="trap-strip"><strong>تنبيهات مهمة قبل الاستخدام:</strong>${p.traps.map(t => `<span>• ${escapeHtml(t)}</span>`).join('')}</div>` : ''}
                  </div>
                ` : ''}

                ${pKeys.length ? `<div class="stack-xs">${pKeys.map(k => `
                  <div class="key-item">
                    <div>
                      <div class="flex-row" style="gap:6px;">
                        <span class="font-bold">${escapeHtml(k.name)}</span>
                        <span class="badge ${k.billingType === 'free' ? 'badge-free' : 'badge-paid'}">${k.billingType === 'free' ? 'مجاني' : 'مدفوع'}</span>
                        ${k.billingType === 'paid' ? `<span class="badge badge-neutral mono">${formatUsd(k.spentUsd)}/${formatUsd(k.monthlyBudgetUsd)}</span>` : '<span class="badge badge-neutral">$0 مضمون</span>'}
                      </div>
                      <div class="text-xs text-muted mono">${escapeHtml(k.secretMasked)} · TPM ${formatNum(k.tpmLimit)} · ${getKeyUsagePct(k)}%</div>
                      ${Object.entries(k.modelLimits || {}).filter(([, m]) => m.rpdLimit || m.tpdLimit || m.rpmLimit || m.tpmLimit).map(([mid, m]) => `<div class="text-xs text-muted mono" style="margin-top:3px;opacity:0.9;"><i data-lucide="layers" width="10" height="10"></i> ${escapeHtml(mid)} · ${m.usedRpd || 0}/${m.rpdLimit || '∞'} يومياً${m.status && m.status !== 'healthy' ? ' · ⚠ ' + escapeHtml(m.status) : ''}</div>`).join('')}
                    </div>
                    <div class="flex-row" style="gap:4px;">
                      <button class="btn btn-xs" data-action="open-edit-key" data-key-id="${escapeHtml(k.id)}"><i data-lucide="settings-2" width="12" height="12"></i> الحدود</button>
                      <button class="btn btn-icon-sm btn-danger" data-action="delete-key" data-key-id="${escapeHtml(k.id)}" title="حذف المفتاح"><i data-lucide="trash-2" width="12" height="12"></i></button>
                    </div>
                  </div>
                `).join('')}</div>` : ''}

                <div class="flex-between" style="margin-top:auto;padding-top:8px;border-top:1px solid var(--border-hairline);">
                  <button class="btn btn-xs btn-primary" data-action="open-add-key" data-provider-id="${escapeHtml(p.id)}"><i data-lucide="plus" width="12" height="12"></i> ${pKeys.length ? 'إضافة مفتاح آخر' : 'ربط مفتاح'}</button>
                  ${confirmDel ? `<span class="inline-confirm"><span>حذف المزوّد؟</span><button class="btn btn-xs btn-danger" data-action="confirm-delete-provider" data-provider-id="${escapeHtml(p.id)}">نعم</button><button class="btn btn-xs" data-action="cancel-confirm">لا</button></span>` : `<button class="btn btn-xs btn-ghost" style="color:var(--danger-text);" data-action="ask-delete-provider" data-provider-id="${escapeHtml(p.id)}"><i data-lucide="trash-2" width="12" height="12"></i> حذف</button>`}
                </div>
              </div>
            `;
          }).join('')}
        </div>
      `;

      const inp = document.getElementById('inputProviderSearch');
      if (inp) inp.addEventListener('input', e => { state.filters.providerSearch = e.target.value; renderProviders(); if (window.lucide) lucide.createIcons(); const n = document.getElementById('inputProviderSearch'); if (n) { n.focus(); n.setSelectionRange(n.value.length, n.value.length); } });
    }

    /* =========================================================================
       5. ANALYTICS (الاستهلاك والإحصائيات)
       ========================================================================= */
    function renderAnalytics() {
      const el = document.getElementById('view-analytics');
      const f = state.filters;
      const mult = f.analyticsRange === 'day' ? 0.15 : f.analyticsRange === 'week' ? 0.45 : 1;
      const filteredKeys = state.keys.filter(k => f.analyticsBilling === 'all' || k.billingType === f.analyticsBilling);
      const totalReq = Math.round(filteredKeys.reduce((a, k) => a + k.usedRpd, 0) * mult);
      const totalTok = Math.round(filteredKeys.reduce((a, k) => a + k.usedTokens, 0) * mult);
      const totalPaid = filteredKeys.reduce((a, k) => a + (k.billingType === 'paid' ? k.spentUsd : 0), 0) * mult;
      const totalSaved = state.connectedApps.reduce((a, x) => a + x.savedUsd, 0) * mult;

      let tableHtml = '';
      if (f.analyticsSubTab === 'keys') {
        tableHtml = `<table><thead><tr><th>المفتاح</th><th>المزود</th><th>الوسم</th><th>الطلبات</th><th>التوكنات</th><th>السقف</th><th>التكلفة</th></tr></thead><tbody>${filteredKeys.map(k => {
          const pct = getKeyUsagePct(k);
          return `<tr><td class="font-bold">${escapeHtml(k.name)}</td><td class="text-sec">${escapeHtml(getProvider(k.providerId)?.name || '-')}</td><td><span class="badge ${k.billingType === 'free' ? 'badge-free' : 'badge-paid'}">${k.billingType === 'free' ? 'مجاني' : 'مدفوع'}</span></td><td class="mono">${formatNum(Math.round(k.usedRpd * mult))}</td><td class="mono">${formatNum(Math.round(k.usedTokens * mult))}</td><td style="min-width:120px;"><div class="flex-between text-xs"><span class="mono">${pct}%</span></div><div class="progress-track"><div class="progress-fill ${k.billingType === 'paid' ? 'paid' : pct >= 80 ? 'warn' : ''}" style="width:${pct}%"></div></div></td><td class="mono font-bold">${k.billingType === 'free' ? '$0.00' : formatUsd(k.spentUsd * mult)}</td></tr>`;
        }).join('')}</tbody></table>`;
      } else if (f.analyticsSubTab === 'models') {
        const rows = [];
        filteredKeys.forEach(k => { const p = getProvider(k.providerId); if (!p) return; const sh = Math.max(1, p.models.length); p.models.forEach(m => rows.push({ m: m.name, p: p.name, kn: k.name, b: k.billingType, req: Math.round((k.usedRpd / sh) * mult), tok: Math.round((k.usedTokens / sh) * mult), lat: k.latencyMs || 340, cost: k.billingType === 'paid' ? (k.spentUsd / sh) * mult : 0 })); });
        tableHtml = `<table><thead><tr><th>النموذج</th><th>المزود والمفتاح</th><th>الوسم</th><th>الطلبات</th><th>التوكنات</th><th>السرعة</th><th>التكلفة</th></tr></thead><tbody>${rows.map(r => `<tr><td class="font-bold">${escapeHtml(r.m)}</td><td class="text-sec">${escapeHtml(r.p)} (${escapeHtml(r.kn)})</td><td><span class="badge ${r.b === 'free' ? 'badge-free' : 'badge-paid'}">${r.b === 'free' ? 'مجاني' : 'مدفوع'}</span></td><td class="mono">${formatNum(r.req)}</td><td class="mono">${formatNum(r.tok)}</td><td class="mono">${r.lat} ms</td><td class="mono font-bold">${formatUsd(r.cost)}</td></tr>`).join('')}</tbody></table>`;
      } else if (f.analyticsSubTab === 'providers') {
        const byP = {};
        filteredKeys.forEach(k => { if (!byP[k.providerId]) byP[k.providerId] = { n: 0, req: 0, tok: 0, cost: 0, lat: 0 }; byP[k.providerId].n++; byP[k.providerId].req += Math.round(k.usedRpd * mult); byP[k.providerId].tok += Math.round(k.usedTokens * mult); byP[k.providerId].cost += (k.billingType === 'paid' ? k.spentUsd * mult : 0); byP[k.providerId].lat += (k.latencyMs || 350); });
        tableHtml = `<table><thead><tr><th>المزود</th><th>المفاتيح</th><th>الطلبات</th><th>التوكنات</th><th>متوسط السرعة</th><th>التكلفة</th></tr></thead><tbody>${Object.entries(byP).map(([pid, d]) => `<tr><td class="font-bold">${escapeHtml(getProvider(pid)?.name || pid)}</td><td class="mono">${d.n}</td><td class="mono">${formatNum(d.req)}</td><td class="mono">${formatNum(d.tok)}</td><td class="mono">${Math.round(d.lat / d.n)} ms</td><td class="mono font-bold">${formatUsd(d.cost)}</td></tr>`).join('')}</tbody></table>`;
      } else if (f.analyticsSubTab === 'ledger') {
        tableHtml = renderLedgerPanelHtml();
      } else {
        tableHtml = `<table><thead><tr><th>التطبيق المرتبط</th><th>القائمة</th><th>الطلبات</th><th>التوكنات</th><th>المدفوع</th><th>التوفير المجاني</th></tr></thead><tbody>${state.connectedApps.map(a => `<tr><td class="font-bold">${escapeHtml(a.name)}</td><td><span class="badge badge-accent mono">/${escapeHtml(a.listSlug)}</span></td><td class="mono">${formatNum(Math.round(a.requests * mult))}</td><td class="mono">${formatNum(Math.round(a.tokens * mult))}</td><td class="mono">${formatUsd(a.paidUsd * mult)}</td><td class="mono font-bold" style="color:var(--free-text)">${formatUsd(a.savedUsd * mult)}</td></tr>`).join('')}</tbody></table>`;
      }

      el.innerHTML = `
        <div class="page-head">
          <div><h1 class="page-title">${t('الاستهلاك والإحصائيات', 'Usage & Analytics')}</h1><p class="page-sub">${t('قياس دقيق للاستهلاك والتوكنات والتكلفة والتوفير لكل نموذج ومفتاح ومزود وتطبيق مرتبط.', 'Precise tracking of tokens, cost and savings per model, key, provider and connected app.')}</p></div>
          <div class="chip-group">
            <button class="chip" aria-pressed="${f.analyticsRange === 'day'}" data-action="analytics-range" data-val="day">اليوم</button>
            <button class="chip" aria-pressed="${f.analyticsRange === 'week'}" data-action="analytics-range" data-val="week">7 أيام</button>
            <button class="chip" aria-pressed="${f.analyticsRange === 'month'}" data-action="analytics-range" data-val="month">هذا الشهر</button>
          </div>
        </div>
        <div class="grid-4" style="margin-bottom:16px;">
          <div class="surface"><div class="metric-label"><span>إجمالي الطلبات</span><i data-lucide="send" width="14" height="14"></i></div><div class="metric-val" style="margin-top:6px;">${formatNum(totalReq)}</div></div>
          <div class="surface"><div class="metric-label"><span>التوكنات المستهلكة</span><i data-lucide="cpu" width="14" height="14"></i></div><div class="metric-val mono" style="margin-top:6px;">${formatNum(Math.round(totalTok / 1000))}K</div></div>
          <div class="surface"><div class="metric-label"><span>الصرف المدفوع</span><i data-lucide="wallet" width="14" height="14"></i></div><div class="metric-val" style="margin-top:6px;color:var(--paid-text);">${formatUsd(totalPaid)}</div></div>
          <div class="surface"><div class="metric-label"><span>التوفير المجاني</span><i data-lucide="piggy-bank" width="14" height="14"></i></div><div class="metric-val" style="margin-top:6px;color:var(--free-text);">${formatUsd(totalSaved)}</div></div>
        </div>
        <div class="grid-2" style="margin-bottom:16px;">
          <div class="surface"><div class="font-bold text-sm" style="margin-bottom:10px;">الاستهلاك حسب المفتاح (آلاف التوكنات)</div><div class="chart-box"><canvas id="chartKeysBar"></canvas></div></div>
          <div class="surface"><div class="font-bold text-sm" style="margin-bottom:10px;">توزيع الطلبات حسب التطبيق المرتبط</div><div class="chart-box"><canvas id="chartAppsDoughnut"></canvas></div></div>
        </div>
        <div class="surface stack-sm">
          <div class="flex-between">
            <div class="chip-group">
              <button class="chip" aria-pressed="${f.analyticsSubTab === 'keys'}" data-action="analytics-subtab" data-val="keys">حسب المفتاح</button>
              <button class="chip" aria-pressed="${f.analyticsSubTab === 'models'}" data-action="analytics-subtab" data-val="models">حسب النموذج</button>
              <button class="chip" aria-pressed="${f.analyticsSubTab === 'providers'}" data-action="analytics-subtab" data-val="providers">حسب المزود</button>
              <button class="chip" aria-pressed="${f.analyticsSubTab === 'apps'}" data-action="analytics-subtab" data-val="apps">حسب التطبيق</button>
              <button class="chip" aria-pressed="${f.analyticsSubTab === 'ledger'}" data-action="analytics-subtab" data-val="ledger">سجل الطلبات</button>
            </div>
            <div class="chip-group">
              <button class="chip" aria-pressed="${f.analyticsBilling === 'all'}" data-action="analytics-billing" data-val="all">الكل</button>
              <button class="chip" aria-pressed="${f.analyticsBilling === 'free'}" data-action="analytics-billing" data-val="free">مجاني</button>
              <button class="chip" aria-pressed="${f.analyticsBilling === 'paid'}" data-action="analytics-billing" data-val="paid">مدفوع</button>
            </div>
          </div>
          <div class="table-wrap">${tableHtml}</div>
        </div>
      `;
      renderAnalyticsCharts(filteredKeys, mult);
      if (f.analyticsSubTab === 'ledger') {
        bindLedgerControls();
        if (hasTauriInvoke() && !state.ledger.loaded) loadLedger();
      }
    }

    /* ---- Request ledger (سجل الطلبات) ---- */
    function renderLedgerPanelHtml() {
      const L = state.ledger;
      const maxPage = Math.max(1, Math.ceil(L.total / L.pageSize));
      const rowsHtml = L.rows.length ? L.rows.map(r => {
        const p = getProvider(r.provider_id);
        const k = state.keys.find(x => x.id === r.key_id);
        const isErr = (r.http_status || 200) >= 400;
        const toks = (r.prompt_tokens || 0) + (r.completion_tokens || 0);
        return `<tr>
          <td class="mono text-xs">${escapeHtml(r.timestamp_utc || '')}</td>
          <td class="text-sec">${escapeHtml(p ? p.name : (r.provider_id || '-'))}</td>
          <td>${escapeHtml(k ? k.name : (r.key_id || '-'))}</td>
          <td class="text-sec">${escapeHtml(r.app_id || '—')}</td>
          <td><span class="mono">${escapeHtml(r.remote_model_id || '-')}</span>${r.failover_triggered ? ' <span class="badge badge-accent">فيلوفير</span>' : ''}</td>
          <td class="mono">${formatNum(toks)}</td>
          <td class="mono font-bold">${formatUsd(r.computed_cost_usd || 0)}</td>
          <td class="mono">${r.latency_ms || 0} ms</td>
          <td>${isErr ? `<span class="badge" style="background:var(--danger-soft);color:var(--danger-text);">${r.http_status}</span>` : '<span class="badge badge-free">200</span>'}</td>
        </tr>`;
      }).join('') : `<tr><td colspan="9" style="text-align:center;padding:24px;" class="text-muted">لا توجد طلبات مطابقة للفلاتر.</td></tr>`;
      return `
        <div class="stack-sm" style="width:100%;">
          <div class="flex-between" style="flex-wrap:wrap;gap:10px;">
            <div style="display:flex;gap:10px;flex-wrap:wrap;align-items:center;">
              <input class="input" id="ledgerModel" placeholder="تصفية باسم النموذج..." style="width:190px;" value="${escapeHtml(L.model)}" />
              <label class="text-xs" style="display:flex;gap:6px;align-items:center;">من <input type="date" id="ledgerFrom" value="${escapeHtml(L.from)}" style="max-width:150px;" /></label>
              <label class="text-xs" style="display:flex;gap:6px;align-items:center;">إلى <input type="date" id="ledgerTo" value="${escapeHtml(L.to)}" style="max-width:150px;" /></label>
              <label class="text-xs" style="display:flex;gap:6px;align-items:center;"><input type="checkbox" id="ledgerErrors" ${L.errorsOnly ? 'checked' : ''} /> الأخطاء فقط</label>
            </div>
            <div class="chip-group">
              <button class="chip" data-action="ledger-refresh">تحديث</button>
              <button class="chip" data-action="ledger-export">تصدير CSV</button>
            </div>
          </div>
          <div class="table-wrap"><table><thead><tr><th>الوقت (UTC)</th><th>المزود</th><th>المفتاح</th><th>التطبيق</th><th>النموذج</th><th>التوكنات</th><th>التكلفة</th><th>المدة</th><th>الحالة</th></tr></thead><tbody>${rowsHtml}</tbody></table></div>
          <div class="flex-between text-xs">
            <span class="text-muted">الإجمالي: ${formatNum(L.total)} طلب</span>
            <div class="chip-group">
              <button class="chip" data-action="ledger-page" data-val="-1" ${L.page <= 1 ? 'disabled' : ''}>السابق</button>
              <span class="chip" style="cursor:default;">صفحة ${L.page} من ${maxPage}</span>
              <button class="chip" data-action="ledger-page" data-val="1" ${L.page >= maxPage ? 'disabled' : ''}>التالي</button>
            </div>
          </div>
        </div>`;
    }

    function bindLedgerControls() {
      const model = document.getElementById('ledgerModel');
      const from = document.getElementById('ledgerFrom');
      const to = document.getElementById('ledgerTo');
      const errs = document.getElementById('ledgerErrors');
      if (model) model.addEventListener('change', () => { state.ledger.model = model.value; state.ledger.page = 1; loadLedger(); });
      if (from) from.addEventListener('change', () => { state.ledger.from = from.value; state.ledger.page = 1; loadLedger(); });
      if (to) to.addEventListener('change', () => { state.ledger.to = to.value; state.ledger.page = 1; loadLedger(); });
      if (errs) errs.addEventListener('change', () => { state.ledger.errorsOnly = errs.checked; state.ledger.page = 1; loadLedger(); });
    }

    function ledgerFiltersPayload() {
      const L = state.ledger;
      return {
        providerId: null,
        appId: null,
        keyId: null,
        remoteModelId: L.model ? L.model : null,
        errorsOnly: !!L.errorsOnly,
        fromUtc: L.from ? L.from + ' 00:00' : null,
        toUtc: L.to ? L.to + ' 23:59' : null
      };
    }

    async function loadLedger() {
      if (!hasTauriInvoke()) { renderAnalytics(); if (window.lucide) lucide.createIcons(); return; }
      const L = state.ledger;
      try {
        const page = await window.__TAURI__.core.invoke('query_ledger', {
          filters: ledgerFiltersPayload(),
          page: L.page,
          pageSize: L.pageSize
        });
        if (page) {
          L.rows = page.rows || [];
          L.total = page.total || 0;
          L.page = page.page || 1;
          L.pageSize = page.pageSize || 25;
          L.loaded = true;
        }
      } catch (e) { /* keep last good rows */ }
      if (state.activeTab === 'analytics' && state.filters.analyticsSubTab === 'ledger') {
        renderAnalytics();
        if (window.lucide) lucide.createIcons();
      }
    }

    async function exportLedgerCsv() {
      if (!hasTauriInvoke()) return showToast('التصدير متاح داخل التطبيق فقط');
      try {
        const csv = await window.__TAURI__.core.invoke('export_ledger_csv', { filters: ledgerFiltersPayload() });
        const blob = new Blob(['\ufeff' + csv], { type: 'text/csv;charset=utf-8' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url; a.download = 'request-ledger.csv';
        document.body.appendChild(a); a.click(); a.remove();
        setTimeout(() => { try { URL.revokeObjectURL(url); } catch (_e) {} }, 1500);
        showToast('تم تصدير سجل الطلبات');
      } catch (e) {
        showToast('تعذر تصدير السجل', true);
      }
    }

    function renderAnalyticsCharts(filteredKeys, mult) {
      if (!window.Chart) return;
      if (charts.bar) { charts.bar.destroy(); charts.bar = null; }
      if (charts.doughnut) { charts.doughnut.destroy(); charts.doughnut = null; }
      const isDark = state.theme === 'dark';
      const txt = isDark ? '#9ba5b8' : '#475569';
      const grid = isDark ? 'rgba(255,255,255,0.06)' : 'rgba(15,23,42,0.08)';

      const barCtx = document.getElementById('chartKeysBar');
      if (barCtx) {
        charts.bar = new Chart(barCtx, {
          type: 'bar',
          data: {
            labels: filteredKeys.map(k => k.name.slice(0, 16)),
            datasets: [{ label: 'K Tokens', data: filteredKeys.map(k => Math.round((k.usedTokens * mult) / 1000)), backgroundColor: filteredKeys.map(k => k.billingType === 'free' ? (isDark ? '#3ECF8E' : '#059669') : '#F59E0B'), borderRadius: 7 }]
          },
          options: { responsive: true, maintainAspectRatio: false, plugins: { legend: { display: false } }, scales: { x: { ticks: { color: txt, font: { size: 11 } }, grid: { display: false } }, y: { ticks: { color: txt, font: { size: 11 } }, grid: { color: grid } } } }
        });
      }
      const dCtx = document.getElementById('chartAppsDoughnut');
      if (dCtx) {
        charts.doughnut = new Chart(dCtx, {
          type: 'doughnut',
          data: {
            labels: state.connectedApps.map(a => a.name),
            datasets: [{ data: state.connectedApps.map(a => Math.round(a.requests * mult)), backgroundColor: [isDark ? '#3ECF8E' : '#059669', isDark ? '#F7F7F5' : '#18181B', '#F59E0B', '#FB7185'], borderWidth: 0 }]
          },
          options: { responsive: true, maintainAspectRatio: false, cutout: '66%', plugins: { legend: { position: 'bottom', labels: { color: txt, font: { size: 11 } } } } }
        });
      }
    }

    /* =========================================================================
       6. CONNECT APPS
       ========================================================================= */
    function renderConnect() {
      const el = document.getElementById('view-connect');
      el.innerHTML = `
        <div class="page-head">
          <div><h1 class="page-title">${t('ربط التطبيقات الخارجية', 'Connect External Apps')}</h1><p class="page-sub">${t('استخدم نقطة الاتصال المحلية في OpenCode وClaude Code وComfyUI وHermes واختر اسم القائمة كنموذج.', 'Use the local endpoint in OpenCode, Claude Code, ComfyUI and Hermes, picking a list name as the model.')}</p></div>
        </div>
        <div class="grid-3">
          ${state.lists.map(l => `
            <div class="surface stack-sm">
              <div class="flex-between"><span class="font-bold">${escapeHtml(l.name)}</span><span class="badge badge-accent mono">${escapeHtml(l.slug)}</span></div>
              <div class="code-block">Base URL: ${escapeHtml(activeProxyBaseUrl)}
API Key:  ${activeLocalApiKey ? escapeHtml(activeLocalApiKey) : '(شغّل تطبيق سطح المكتب ليظهر المفتاح هنا)'}
Model:    ${escapeHtml(l.slug)}</div>
              <div class="flex-between">
                <button class="btn btn-xs" data-action="copy-text" data-text="${escapeHtml(activeProxyBaseUrl)}"><i data-lucide="copy" width="12" height="12"></i> نسخ الرابط</button>
                <button class="btn btn-xs" data-action="copy-text" data-text="${escapeHtml(activeLocalApiKey)}"><i data-lucide="key-round" width="12" height="12"></i> نسخ المفتاح</button>
                <button class="btn btn-xs btn-free" data-action="test-connect" data-list-name="${escapeHtml(l.name)}"><i data-lucide="check-circle-2" width="12" height="12"></i> اختبار</button>
              </div>
            </div>
          `).join('')}
        </div>
      `;
    }

    /* =========================================================================
       FLOATING MONITOR HUD
       ========================================================================= */
    function renderFloatingWidget() {
      const w = document.getElementById('floatingWidget');
      const body = document.getElementById('fwBody');
      const btn = document.getElementById('fwToggleBtn');
      w.classList.toggle('collapsed', state.floatingCollapsed);
      body.classList.toggle('hidden', state.floatingCollapsed);
      document.getElementById('fwCountBadge').textContent = `${state.lists.length} قوائم`;
      btn.innerHTML = `<i data-lucide="${state.floatingCollapsed ? 'chevron-up' : 'chevron-down'}" width="16" height="16"></i>`;
      if (state.floatingCollapsed) return;

      body.innerHTML = state.lists.map(list => {
        const entry = list.items[list.activeIndex] || list.items[0];
        const k = entry ? getKey(entry.keyId) : null;
        const m = entry ? getModelObj(entry.providerId, entry.modelId) : null;
        const pct = getKeyUsagePct(k);
        const isPaid = k && k.billingType === 'paid';
        const barClass = isPaid ? 'paid' : (pct >= 85 ? 'danger' : pct >= 65 ? 'warn' : '');
        return `
          <div class="hud-row">
            <div class="flex-between"><span class="font-bold text-xs">${escapeHtml(list.name)}</span><span class="badge badge-neutral mono" style="font-size:10.5px;">#${list.items.length ? list.activeIndex + 1 : 0}/${list.items.length}</span></div>
            ${entry && k && m ? `
              <div class="flex-between">
                <div style="min-width:0;"><div class="text-xs font-bold" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${escapeHtml(m.name)}</div><div class="text-xs text-muted">${escapeHtml(k.name)}</div></div>
                <span class="badge ${isPaid ? 'badge-paid' : 'badge-free'}" style="font-size:10.5px;">${isPaid ? 'مدفوع' : 'مجاني'}</span>
              </div>
              <div class="flex-between" style="gap:8px;">
                <div class="progress-track" style="flex:1;"><div class="progress-fill ${barClass}" style="width:${pct}%"></div></div>
                <span class="mono text-xs">${pct}%</span>
                <button class="btn btn-icon-sm" title="التبديل للتالي" data-action="failover-list" data-list-id="${escapeHtml(list.id)}"><i data-lucide="skip-forward" width="12" height="12"></i></button>
              </div>
            ` : `<div class="text-xs text-muted">فارغة</div>`}
          </div>
        `;
      }).join('');
    }

    /* =========================================================================
       ui-sdk COMMAND PALETTE (Ctrl+K) & MODALS
       ========================================================================= */
    let lastModalOpener = null;
    function openModal(html) {
      lastModalOpener = document.activeElement;
      document.getElementById('modalPanel').innerHTML = html;
      document.getElementById('modalRoot').classList.remove('hidden');
      if (window.lucide) lucide.createIcons();
      // Focus management (constitution §3): focus the first control inside the modal.
      const firstFocusable = document.getElementById('modalPanel')
        .querySelector('input, select, textarea, button:not([data-action="close-modal"])');
      if (firstFocusable) firstFocusable.focus();
    }
    function closeModal() {
      document.getElementById('modalRoot').classList.add('hidden');
      document.getElementById('modalPanel').innerHTML = '';
      // Return focus to the element that opened the modal.
      if (lastModalOpener && typeof lastModalOpener.focus === 'function' && document.contains(lastModalOpener)) {
        lastModalOpener.focus();
      }
      lastModalOpener = null;
    }

    function openCommandPalette() {
      openModal(`
        <div class="modal-header" style="padding:12px 16px;">
          <div class="search-wrap" style="width:100%;">
            <i data-lucide="search" width="15" height="15"></i>
            <input class="input" id="cmdInput" placeholder="اكتب للانتقال السريع أو البحث في المزوّدين والقوائم..." autofocus />
          </div>
        </div>
        <div class="modal-body" id="cmdResults" style="padding:10px 12px;max-height:380px;overflow-y:auto;gap:4px;"></div>
      `);
      const inp = document.getElementById('cmdInput');
      const res = document.getElementById('cmdResults');

      function updateCmd(q = '') {
        const ql = q.trim().toLowerCase();
        const actions = [
          { label: 'معالج البدء السريع (3 خطوات لربط أول مفتاح مجاني)', sub: 'للمستخدم الجديد', icon: 'sparkles', run: () => openOnboardingWizard() },
          { label: 'إنشاء قائمة ذكية جديدة', sub: 'إجراء سريع', icon: 'list-plus', run: () => openListModal() },
          { label: 'إضافة مفتاح API (مجاني أو مدفوع)', sub: 'إجراء سريع', icon: 'key-round', run: () => openKeyModal() },
          { label: 'إضافة مزود API مدفوع جديد', sub: 'OpenAI / Claude / DeepSeek', icon: 'wallet', run: () => openAddProviderModal('paid') },
          { label: 'عرض صفحة الاستهلاك والإحصائيات', sub: 'التحليلات', icon: 'bar-chart-3', run: () => { state.activeTab = 'analytics'; closeModal(); renderAll(); } },
          { label: 'فتح / طي شريط المتابعة السريع', sub: 'HUD', icon: 'panel-bottom-open', run: () => { state.floatingCollapsed = !state.floatingCollapsed; closeModal(); renderAll(); } },
          { label: 'تصدير أو استيراد الإعدادات كملف JSON', sub: 'نسخ احتياطي واستعادة', icon: 'file-json-2', run: () => openBackupModal() },
          ...state.providers.map(p => ({ label: p.name, sub: REQ_TYPES[p.reqType]?.label || '', icon: 'server', run: () => { state.filters.providerSearch = p.name; state.activeTab = 'providers'; closeModal(); renderAll(); } }))
        ].filter(a => !ql || a.label.toLowerCase().includes(ql) || a.sub.toLowerCase().includes(ql)).slice(0, 12);

        res.innerHTML = actions.map((a, i) => `
          <button class="cmd-item ${i === 0 ? 'focused' : ''}" data-cmd-idx="${i}">
            <span class="flex-row" style="gap:9px;"><i data-lucide="${a.icon}" width="15" height="15" style="color:var(--accent)"></i><span class="text-sm font-bold">${escapeHtml(a.label)}</span></span>
            <span class="text-xs text-muted">${escapeHtml(a.sub)}</span>
          </button>
        `).join('') || `<div class="text-sm text-muted" style="padding:12px;">لا توجد نتائج مطابقة</div>`;
        if (window.lucide) lucide.createIcons();
        res.querySelectorAll('[data-cmd-idx]').forEach(btn => {
          btn.addEventListener('click', () => actions[Number(btn.dataset.cmdIdx)].run());
        });
      }
      let focusedIdx = 0;
      let currentActions = [];
      const origUpdateCmd = updateCmd;
      function syncFocus() {
        res.querySelectorAll('[data-cmd-idx]').forEach((el, idx) => {
          el.classList.toggle('focused', idx === focusedIdx);
          if (idx === focusedIdx) el.scrollIntoView({ block: 'nearest' });
        });
      }
      function runCmdUpdate(q = '') {
        focusedIdx = 0;
        origUpdateCmd(q);
        currentActions = Array.from(res.querySelectorAll('[data-cmd-idx]'));
        syncFocus();
      }
      runCmdUpdate('');
      inp.addEventListener('input', e => runCmdUpdate(e.target.value));
      inp.addEventListener('keydown', e => {
        if (!currentActions.length) return;
        if (e.key === 'ArrowDown') { e.preventDefault(); focusedIdx = (focusedIdx + 1) % currentActions.length; syncFocus(); }
        else if (e.key === 'ArrowUp') { e.preventDefault(); focusedIdx = (focusedIdx - 1 + currentActions.length) % currentActions.length; syncFocus(); }
        else if (e.key === 'Enter') { e.preventDefault(); currentActions[focusedIdx]?.click(); }
      });
      setTimeout(() => inp.focus(), 20);
    }

    function openListModal(listId = null) {
      const ex = listId ? state.lists.find(l => l.id === listId) : null;
      // Mutable selection state kept in a Set so chips always render from it.
      const selCaps = new Set(ex && Array.isArray(ex.requiredCaps) ? ex.requiredCaps : ['text']);
      openModal(`
        <div class="modal-header"><h3 class="font-bold">${ex ? 'تعديل القائمة' : 'إنشاء قائمة جديدة'}</h3><button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button></div>
        <div class="modal-body">
          <div class="form-grid">
            <div class="form-field"><label class="form-label">اسم القائمة</label><input class="input" id="mListName" value="${escapeHtml(ex?.name || '')}" placeholder="مثلاً: البرمجة اليومية" /></div>
            <div class="form-field"><label class="form-label">الاسم المختصر للربط</label><input class="input mono" id="mListSlug" value="${escapeHtml(ex?.slug || '')}" placeholder="coding-pro" /></div>
            <div class="form-field full"><label class="form-label">الوصف</label><input class="input" id="mListDesc" value="${escapeHtml(ex?.desc || '')}" placeholder="وصف مختصر لاستخدام القائمة" /></div>
            <div class="form-field full">
              <label class="form-label">القدرات المطلوبة (تُرشّح النماذج المطابقة عند الإضافة — وقابلة للتعديل لاحقاً من صفحة القائمة)</label>
              <div class="chip-group" id="mListCaps"></div>
            </div>
          </div>
        </div>
        <div class="modal-footer"><button class="btn" data-action="close-modal">إلغاء</button><button class="btn btn-primary" id="btnSaveList">${ex ? 'حفظ' : 'إنشاء'}</button></div>
      `);
      const capsWrap = document.getElementById('mListCaps');
      function drawCaps() {
        capsWrap.innerHTML = Object.entries(CAPABILITIES).map(([k, v]) =>
          `<button type="button" class="chip" aria-pressed="${selCaps.has(k)}" data-cap-pick="${k}"><i data-lucide="${v.icon}" width="13" height="13"></i><span>${v.label}</span></button>`
        ).join('');
        if (window.lucide) lucide.createIcons();
        capsWrap.querySelectorAll('[data-cap-pick]').forEach(b => b.addEventListener('click', () => {
          const cap = b.dataset.capPick;
          if (selCaps.has(cap)) selCaps.delete(cap); else selCaps.add(cap);
          drawCaps();
        }));
      }
      drawCaps();
      document.getElementById('btnSaveList').addEventListener('click', () => {
        const name = document.getElementById('mListName').value.trim();
        if (!name) { showToast('يرجى إدخال اسم القائمة'); return; }
        const slug = (document.getElementById('mListSlug').value.trim() || name.toLowerCase().replace(/\s+/g, '-')).replace(/[^a-z0-9-_]/gi, '') || 'list';
        const desc = document.getElementById('mListDesc').value.trim();
        const caps = Array.from(selCaps);
        if (ex) { Object.assign(ex, { name, slug, desc, requiredCaps: caps }); syncListToTauri(ex).catch(() => {}); showToast('تم تحديث القائمة'); }
        else { const id = 'list-' + Date.now(); const nl = { id, name, slug, desc, requiredCaps: caps, privacyOnly: false, noConsecutiveProvider: false, activeIndex: 0, failovers: 0, items: [] }; state.lists.push(nl); syncListToTauri(nl).catch(() => {}); state.selectedListId = id; state.activeTab = 'lists'; showToast(`تم إنشاء «${name}»`); }
        closeModal(); renderAll();
      });
    }

    function openAddStepModal(listId) {
      const list = state.lists.find(l => l.id === listId);
      if (!list) return;
      let pickBill = 'all';
      let search = '';
      const reqCaps = Array.isArray(list.requiredCaps) ? list.requiredCaps : [];
      const modelMatchesRequiredCaps = (m) =>
        !reqCaps.length || reqCaps.every(c => (m.caps || []).includes(c));
      function draw() {
        const opts = [];
        state.keys.forEach(k => {
          if (pickBill !== 'all' && k.billingType !== pickBill) return;
          const p = getProvider(k.providerId);
          if (!p) return;
          p.models.forEach(m => { if (modelMatchesRequiredCaps(m)) opts.push({ p, k, m }); });
        });
        const q = search.trim().toLowerCase();
        const visible = q
          ? opts.filter(o =>
              o.m.name.toLowerCase().includes(q) ||
              o.m.id.toLowerCase().includes(q) ||
              o.p.name.toLowerCase().includes(q) ||
              o.k.name.toLowerCase().includes(q))
          : opts;
        openModal(`
          <div class="modal-header"><h3 class="font-bold">إضافة نموذج ومفتاح إلى «${escapeHtml(list.name)}»</h3><button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button></div>
          <div class="modal-body">
            <div class="search-wrap">
              <i data-lucide="search" width="15" height="15"></i>
              <input class="input" id="mStepSearch" placeholder="ابحث باسم النموذج أو المزود أو المفتاح..." value="${escapeHtml(search)}" />
            </div>
            <div class="flex-row">
              <div class="chip-group">
                <button class="chip" aria-pressed="${pickBill === 'all'}" data-pb="all">الكل</button>
                <button class="chip" aria-pressed="${pickBill === 'free'}" data-pb="free">مجاني فقط</button>
                <button class="chip" aria-pressed="${pickBill === 'paid'}" data-pb="paid">مدفوع فقط</button>
              </div>
              ${reqCaps.length ? `<span class="text-xs text-sec">مُرشّح حسب قدرات القائمة: ${reqCaps.map(c => `<span class="badge badge-neutral">${CAPABILITIES[c]?.label || c}</span>`).join('')}</span>` : '<span class="text-xs text-muted">لا قدرات مطلوبة — تظهر كل النماذج</span>'}
            </div>
            <div class="stack-xs" style="max-height:360px;overflow-y:auto;">
              ${visible.length ? visible.map(o => `<div class="key-item"><div><div class="flex-row" style="gap:6px;"><span class="font-bold text-sm">${escapeHtml(o.m.name)}</span><span class="badge ${o.k.billingType === 'free' ? 'badge-free' : 'badge-paid'}">${o.k.billingType === 'free' ? 'مجاني' : 'مدفوع'}</span></div><div class="text-xs text-muted">${escapeHtml(o.p.name)} · ${escapeHtml(o.k.name)}</div></div><button class="btn btn-xs btn-primary" data-padd="${escapeHtml(o.p.id)}|${escapeHtml(o.k.id)}|${escapeHtml(o.m.id)}">إضافة</button></div>`).join('') : `<div class="trap-strip">${q ? 'لا توجد نماذج مطابقة لبحثك.' : `لا توجد نماذج مطابقة للقدرات المطلوبة (${reqCaps.map(c => CAPABILITIES[c]?.label || c).join('، ')}). عدّل القدرات من صفحة القائمة أو أضف مفاتيحاً لمزوّدين تدعمها.`}</div>`}
            </div>
          </div>
        `);
        const searchInput = document.getElementById('mStepSearch');
        searchInput.addEventListener('input', e => {
          search = e.target.value;
          draw();
          const n = document.getElementById('mStepSearch');
          if (n) { n.focus(); n.setSelectionRange(n.value.length, n.value.length); }
        });
        document.querySelectorAll('[data-pb]').forEach(b => b.addEventListener('click', () => { pickBill = b.dataset.pb; draw(); }));
        document.querySelectorAll('[data-padd]').forEach(b => b.addEventListener('click', () => {
          const [providerId, keyId, modelId] = b.dataset.padd.split('|');
          if (list.noConsecutiveProvider && list.items.length && list.items[list.items.length - 1].providerId === providerId) { showToast('منع تكرار نفس المزود متتالياً مفعّل'); return; }
          list.items.push({ uid: 'st-' + Date.now() + Math.random().toString(36).slice(2, 5), providerId, keyId, modelId });
          syncListToTauri(list).catch(() => {});
          closeModal(); renderAll(); showToast('تمت الإضافة للقائمة');
        }));
      }
      draw();
    }

    /* =========================================================================
       TAURI V2 BRIDGE: LIVE /v1/models VERIFICATION + BROWSER FALLBACK
       ========================================================================= */
    let activeProxyBaseUrl = 'http://127.0.0.1:4040/v1';
    let activeProxyPort = 4040;
    // The real per-device token (lrk_...) arrives from get_proxy_info at startup;
    // never hardcode a fake key here.
    let activeLocalApiKey = '';

    function hasTauriInvoke() {
      return Boolean(window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function');
    }

    function getSafeDefaultRpd(prov) {
      if (!prov) return 100;
      if (prov.reqType === 'card_required') return 30; // ~900/month safely below 1,000/month free tier ($0.00 Guard)
      if (prov.id === 'p-sambanova') return 20;
      if (prov.id === 'p-openrouter') return 50;
      return 500;
    }

    async function invokeTauriSafe(cmd, args = {}, label = '') {
      if (!hasTauriInvoke()) return null;
      try {
        return await window.__TAURI__.core.invoke(cmd, args);
      } catch (err) {
        const msg = label ? `${label}: ${err}` : `تعذر المزامنة مع المحرك المحلي (${cmd}): ${err}`;
        showToast(msg, 'error');
        throw err;
      }
    }

    function toRustProvider(p) {
      return {
        id: p.id, name: p.name, category: p.category || 'llm',
        billing_mode: p.billingMode === 'paid' ? 'paid' : 'free',
        req_type: p.reqType || 'no_card', req_details: p.reqDetails || '',
        safe_procedure: p.safeProcedure || '', traps: Array.isArray(p.traps) ? p.traps : [],
        multi_key_policy: p.multiKeyPolicy === 'prohibited' ? 'prohibited' : 'allowed',
        multi_key_note: p.multiKeyNote || '', base_url: p.baseUrl || 'https://api.openai.com/v1',
        protocol: p.protocol || 'openai',
        reset_timezone: 'UTC', trains_on_free_data: !p.privacyNoTrain, is_enabled: true
      };
    }

    function toRustKey(k) {
      const isFree = k.billingType !== 'paid';
      return {
        id: k.id, provider_id: k.providerId, key_name: k.name,
        billing_tag: isFree ? 'free' : 'paid',
        keychain_ref: 'kc_' + k.id, secret_masked: k.secretMasked || '***',
        zero_charge_guard: isFree, zero_charge_hard_stop_pct: 0.95,
        rpm_limit: k.rpmLimit || 30, rpd_limit: k.rpdLimit || 500,
        tpm_limit: k.tpmLimit || 50000, tpd_limit: k.tpdLimit || ((k.tpmLimit || 50000) * 10),
        monthly_budget_usd: isFree ? 0 : (k.monthlyBudgetUsd || 0),
        daily_budget_usd: isFree ? 0 : (k.dailyBudgetUsd || 0),
        input_price_per_1m_usd: isFree ? 0 : (k.inputPricePer1M || 0),
        output_price_per_1m_usd: isFree ? 0 : (k.outputPricePer1M || 0),
        cap_action: isFree ? 'stop_and_failover' : (k.capAction || 'stop_and_failover'),
        status: k.status === 'rate_limited' ? 'soft_cooldown' : 'healthy',
        cooldown_until_utc: null,
        used_requests_today: k.usedRpd || 0, used_tokens_today: k.usedTokens || 0,
        spent_today_usd: isFree ? 0 : (k.spentUsd || 0), spent_month_usd: isFree ? 0 : (k.spentUsd || 0),
        last_reset_date: null, last_reset_month: null, is_enabled: true,
        model_limits: Object.fromEntries(Object.entries(k.modelLimits || {}).map(([mid, m]) => [mid, {
          rpm_limit: m.rpmLimit ?? null,
          rpd_limit: m.rpdLimit ?? null,
          tpm_limit: m.tpmLimit ?? null,
          tpd_limit: m.tpdLimit ?? null
        }]))
      };
    }

    function toRustProfile(l) {
      return {
        id: l.id, slug: l.slug, title: l.name,
        filter_tags: Array.isArray(l.requiredCaps) ? l.requiredCaps : [],
        min_context_window: 0, enforce_filter_mode: 'hard',
        no_consecutive_prov: !!l.noConsecutiveProvider, strict_unique_prov: false,
        no_training_only: !!l.privacyOnly, ttft_timeout_ms: 8000,
        ordered_model_ids: [],
        ordered_key_items: (l.items || []).map(it => {
          const m = getModelObj(it.providerId, it.modelId);
          const capsArr = Array.isArray(m?.caps) ? m.caps : ['text'];
          const rawCtx = String(m?.ctx || '128000').toUpperCase().trim();
          let ctxNum = 128000;
          if (rawCtx.endsWith('M')) ctxNum = Math.round(parseFloat(rawCtx) * 1000000) || 1000000;
          else if (rawCtx.endsWith('K')) ctxNum = Math.round(parseFloat(rawCtx) * 1000) || 128000;
          else ctxNum = parseInt(rawCtx.replace(/[^0-9]/g, ''), 10) || 128000;
          return {
            id: it.uid, provider_id: it.providerId, key_id: it.keyId,
            remote_model_id: it.modelId, display_name: m ? m.name : it.modelId,
            capabilities: {
              text: capsArr.includes('text') || capsArr.includes('code') || true,
              vision: capsArr.includes('vision'),
              image_gen: capsArr.includes('image'),
              video: capsArr.includes('video'),
              audio_in: capsArr.includes('audio'),
              audio_out: capsArr.includes('tts') || capsArr.includes('audio'),
              tools: capsArr.includes('tools') || capsArr.includes('code') || capsArr.includes('text'),
              reasoning: capsArr.includes('reason'),
              json: true
            },
            context_window: ctxNum, is_enabled: true
          };
        })
      };
    }

    async function syncProviderToTauri(p) {
      if (!hasTauriInvoke() || !p) return;
      await invokeTauriSafe('upsert_provider', { provider: toRustProvider(p) }, 'فشل حفظ المزوّد في SQLite');
    }
    async function deleteProviderInTauri(providerId) {
      if (!hasTauriInvoke() || !providerId) return;
      await invokeTauriSafe('delete_provider', { providerId }, 'فشل حذف المزوّد من SQLite');
    }
    async function syncKeyToTauri(k, rawSecret = null) {
      if (!hasTauriInvoke() || !k) return;
      const p = getProvider(k.providerId);
      // Sequence provider upsert BEFORE key upsert so SQLite Foreign Key constraint never races
      if (p) await syncProviderToTauri(p);
      await invokeTauriSafe('upsert_api_key', { key: toRustKey(k), rawSecret: rawSecret || null }, 'فشل حفظ المفتاح في SQLite');
    }
    async function deleteKeyInTauri(keyId) {
      if (!hasTauriInvoke() || !keyId) return;
      await invokeTauriSafe('delete_api_key', { keyId }, 'فشل حذف المفتاح من SQLite');
    }
    async function syncListToTauri(l) {
      if (!hasTauriInvoke() || !l) return;
      // Ensure every referenced provider & key exists in SQLite before saving profile items
      const seenProv = new Set();
      const seenKey = new Set();
      for (const it of (l.items || [])) {
        if (it.providerId && !seenProv.has(it.providerId)) {
          seenProv.add(it.providerId);
          const p = getProvider(it.providerId);
          if (p) await syncProviderToTauri(p);
        }
        if (it.keyId && !seenKey.has(it.keyId)) {
          seenKey.add(it.keyId);
          const k = getKey(it.keyId);
          if (k) await invokeTauriSafe('upsert_api_key', { key: toRustKey(k), rawSecret: null }, 'فشل مزامنة مفتاح القائمة');
        }
      }
      await invokeTauriSafe('upsert_routing_profile', { profile: toRustProfile(l) }, 'فشل حفظ القائمة في SQLite');
    }
    async function deleteListInTauri(profileId) {
      if (!hasTauriInvoke() || !profileId) return;
      await invokeTauriSafe('delete_routing_profile', { profileId }, 'فشل حذف القائمة من SQLite');
    }
    async function upsertModelAliasInTauri(alias, targetSlug) {
      if (!hasTauriInvoke()) return;
      await invokeTauriSafe('upsert_model_alias', { alias, targetSlug }, 'فشل حفظ الاسم المستعار في SQLite');
    }
    async function deleteModelAliasInTauri(alias) {
      if (!hasTauriInvoke()) return;
      await invokeTauriSafe('delete_model_alias', { alias }, 'فشل حذف الاسم المستعار من SQLite');
    }

    function openAliasModal() {
      const options = state.lists.map(l => `<option value="${escapeHtml(l.slug)}" ${l.id === state.selectedListId ? 'selected' : ''}>${escapeHtml(l.name)} (/${escapeHtml(l.slug)})</option>`).join('');
      openModal(`
        <div class="modal-header"><h3 class="font-bold">اسم مستعار جديد</h3><button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button></div>
        <div class="modal-body">
          <div class="form-grid">
            <div class="form-field"><label class="form-label">الاسم المستعار (ما يستدعي به التطبيق البروكسي)</label><input class="input mono" id="mAliasName" placeholder="gpt-4o" /></div>
            <div class="form-field"><label class="form-label">القائمة الهدف</label><select class="input" id="mAliasTarget">${options}</select></div>
          </div>
          <p class="text-xs text-muted" style="margin-top:10px;">مثال: اضبط اسم النموذج في تطبيقك على <span class="mono">gpt-4o</span> وسيُوجَّه الطلب تلقائياً عبر القائمة المحددة مع كامل قواعد التبديل والحماية.</p>
        </div>
        <div class="modal-footer"><button class="btn btn-ghost" data-action="close-modal">إلغاء</button><button class="btn btn-primary" id="btnSaveAlias" data-action="save-alias">حفظ الاسم المستعار</button></div>
      `);
      const nameInp = document.getElementById('mAliasName');
      if (nameInp) nameInp.focus();
    }

    function fromRustKey(rk) {
      return {
        id: rk.id, providerId: rk.provider_id, name: rk.key_name,
        billingType: rk.billing_tag === 'paid' ? 'paid' : 'free',
        secretMasked: rk.secret_masked || '***',
        status: rk.status === 'healthy' ? 'active' : 'rate_limited',
        zeroChargeGuard: Boolean(rk.zero_charge_guard),
        rpmLimit: rk.rpm_limit || 30, tpmLimit: rk.tpm_limit || 50000,
        rpdLimit: rk.rpd_limit || 500, tpdLimit: rk.tpd_limit || 500000,
        usedRpd: rk.used_requests_today || 0, usedTokens: rk.used_tokens_today || 0,
        monthlyBudgetUsd: rk.monthly_budget_usd || 0, dailyBudgetUsd: rk.daily_budget_usd || 0,
        spentUsd: rk.spent_month_usd || rk.spent_today_usd || 0,
        inputPricePer1M: rk.input_price_per_1m_usd || 0, outputPricePer1M: rk.output_price_per_1m_usd || 0,
        capAction: rk.cap_action || 'stop_and_failover',
        resetLabel: rk.billing_tag === 'free' ? 'يومي ($0 مضمون)' : 'شهري',
        latencyMs: 240,
        modelLimits: Object.fromEntries(Object.entries(rk.model_limits || {}).map(([mid, m]) => [mid, {
          rpmLimit: m.rpm_limit ?? null,
          rpdLimit: m.rpd_limit ?? null,
          tpmLimit: m.tpm_limit ?? null,
          tpdLimit: m.tpd_limit ?? null,
          status: m.status || 'healthy',
          usedRpd: m.used_requests_today || 0,
          usedTokens: m.used_tokens_today || 0
        }]))
      };
    }

    function fromRustProfile(rp) {
      return {
        id: rp.id, name: rp.title, slug: rp.slug, desc: '',
        requiredCaps: Array.isArray(rp.filter_tags) ? rp.filter_tags : [],
        privacyOnly: Boolean(rp.no_training_only),
        noConsecutiveProvider: Boolean(rp.no_consecutive_prov),
        activeIndex: 0, failovers: 0,
        items: (rp.ordered_key_items || []).map(it => ({
          uid: it.id, providerId: it.provider_id, keyId: it.key_id, modelId: it.remote_model_id
        }))
      };
    }

    async function refreshLiveAnalyticsFromTauri() {
      if (!hasTauriInvoke()) return;
      try {
        const snap = await window.__TAURI__.core.invoke('get_usage_analytics');
        if (!snap) return;
        state.liveAnalytics = snap;
        state.connectedApps = (snap.by_app || []).map((row, idx) => ({
          id: 'app-live-' + idx,
          name: row.label,
          listSlug: 'live',
          requests: row.requests || 0,
          tokens: row.tokens || 0,
          paidUsd: Number((row.cost_usd || 0).toFixed(4)),
          savedUsd: Number((row.saved_usd || 0).toFixed(4))
        }));
      } catch (_e) {}
    }

    async function hydrateFromTauriDb() {
      if (!hasTauriInvoke()) return;
      try {
        const snap = await window.__TAURI__.core.invoke('load_app_state');
        if (snap) {
          // Keep full 45-provider catalog and merge any custom/saved providers from SQLite
          if (Array.isArray(snap.providers) && snap.providers.length) {
            const byId = new Map(state.providers.map(p => [p.id, p]));
            snap.providers.forEach(rp => {
              if (!byId.has(rp.id)) {
                state.providers.push({
                  id: rp.id, name: rp.name, category: rp.category || 'llm',
                  billingMode: rp.billing_mode === 'paid' ? 'paid' : 'free',
                  reqType: rp.req_type || 'no_card', reqDetails: rp.req_details || '',
                  safeProcedure: rp.safe_procedure || '', traps: rp.traps || [],
                  multiKeyPolicy: rp.multi_key_policy || 'allowed', multiKeyNote: rp.multi_key_note || '',
                  baseUrl: rp.base_url || '', privacyNoTrain: !rp.trains_on_free_data,
                  protocol: rp.protocol || 'openai', models: []
                });
              }
            });
          }
          // In real desktop mode, SQLite is the single source of truth (never show fake demo keys/lists)
          state.keys = Array.isArray(snap.keys) ? snap.keys.map(fromRustKey) : [];
          state.lists = Array.isArray(snap.profiles) ? snap.profiles.map(fromRustProfile) : [];
          state.aliases = Array.isArray(snap.aliases)
            ? snap.aliases.map(a => ({ alias: a.alias, targetSlug: a.target_slug }))
            : [];
          state.selectedListId = state.lists[0]?.id || null;
          state.connectedApps = [];
        }
        await refreshLiveAnalyticsFromTauri();
        renderAll();
      } catch (err) {
        showToast('تعذر تحميل البيانات من SQLite: ' + err, 'error');
      }
    }

    function mapDiscoveredModelToUi(dm) {
      const caps = [];
      const c = dm.capabilities || {};
      const t = dm.traits || {};
      if (c.text) caps.push('text');
      if (t.coding) caps.push('code');
      if (c.vision) caps.push('vision');
      if (c.audio_in || c.audio_out) caps.push('audio');
      if (c.image_gen) caps.push('image');
      if (c.reasoning) caps.push('reason');
      if (t.fast) caps.push('fast');
      if (!caps.length) caps.push('text');
      const ctxVal = Number(dm.context_window) || 128000;
      const ctxLabel = ctxVal >= 1000000 ? `${Math.round(ctxVal / 1000000)}M` : `${Math.round(ctxVal / 1000)}K`;
      return {
        id: dm.remote_model_id || dm.id || 'unknown-model',
        name: dm.display_name || dm.remote_model_id || dm.id || 'Model',
        caps,
        ctx: ctxLabel
      };
    }

    function mergeDiscoveredModels(prov, discoveredModels) {
      if (!prov || !Array.isArray(discoveredModels) || !discoveredModels.length) return 0;
      const existing = new Set((prov.models || []).map(m => m.id));
      let added = 0;
      discoveredModels.forEach(dm => {
        const uiModel = dm.remote_model_id ? mapDiscoveredModelToUi(dm) : dm;
        if (uiModel.id && !existing.has(uiModel.id)) {
          prov.models.unshift(uiModel);
          existing.add(uiModel.id);
          added++;
        }
      });
      return added;
    }

    async function verifyAndDiscoverModelsBridge(prov, rawApiKey) {
      const apiKey = (rawApiKey || '').trim();
      const baseUrl = (prov && prov.baseUrl) ? prov.baseUrl : 'https://api.openai.com/v1';

      if (hasTauriInvoke()) {
        try {
          const res = await window.__TAURI__.core.invoke('verify_and_discover_models', {
            baseUrl,
            apiKey
          });
          const addedCount = res && res.ok ? mergeDiscoveredModels(prov, res.discovered_models) : 0;
          return {
            ...res,
            mode: 'tauri_live',
            addedCount
          };
        } catch (err) {
          return {
            status: 'network_error',
            ok: false,
            http_status: null,
            latency_ms: 0,
            message_ar: `تعذر استدعاء محرك الفحص المحلي (${String(err)})`,
            discovered_models: [],
            mode: 'tauri_live',
            addedCount: 0
          };
        }
      }

      // Automatic graceful browser fallback when running outside Tauri desktop runtime
      await new Promise(resolve => setTimeout(resolve, 360));
      const catalogModels = (prov && Array.isArray(prov.models) ? prov.models : []).map(m => ({
        remote_model_id: m.id,
        display_name: m.name,
        capabilities: {
          text: (m.caps || []).includes('text'),
          vision: (m.caps || []).includes('vision'),
          audio_in: (m.caps || []).includes('audio'),
          audio_out: (m.caps || []).includes('audio'),
          image_gen: (m.caps || []).includes('image'),
          reasoning: (m.caps || []).includes('reason')
        },
        traits: {
          coding: (m.caps || []).includes('code'),
          fast: (m.caps || []).includes('fast')
        },
        context_window: m.ctx === '1M' ? 1000000 : 128000
      }));

      if (apiKey && apiKey.length < 6) {
        return {
          status: 'invalid_key',
          ok: false,
          http_status: 401,
          latency_ms: 145,
          message_ar: 'المفتاح قصير جداً أو غير صالح — تأكد من نسخه كاملاً دون مسافات (معاينة المتصفح).',
          discovered_models: [],
          mode: 'browser_fallback',
          addedCount: 0
        };
      }

      const latency = 185 + Math.floor(Math.random() * 75);
      return {
        status: 'valid',
        ok: true,
        http_status: 200,
        latency_ms: latency,
        message_ar: apiKey
          ? `تم التحقق بنجاح (معاينة المتصفح) — جاهز بـ ${catalogModels.length} نموذج. الفحص الشبكي الحي عبر /v1/models يعمل تلقائياً داخل تطبيق سطح المكتب.`
          : `وضع المعاينة التجريبي في المتصفح — تم تجهيز ${catalogModels.length} نموذج متاح للتجربة الفورية.`,
        discovered_models: catalogModels,
        mode: 'browser_fallback',
        addedCount: 0
      };
    }

    function renderVerifyResultHtml(res) {
      if (!res) return '';
      const modeBadge = res.mode === 'tauri_live'
        ? '<span class="badge badge-accent">فحص حي عبر Rust</span>'
        : '<span class="badge badge-neutral">معاينة المتصفح</span>';
      const statusColor = res.status === 'valid'
        ? 'var(--free-soft);border-color:var(--free-border);color:var(--free-text);'
        : res.status === 'rate_limited'
          ? 'var(--warn-soft);border-color:var(--warn-border);color:var(--warn-text);'
          : 'var(--danger-soft);border-color:var(--danger-border);color:var(--danger-text);';
      const models = Array.isArray(res.discovered_models) ? res.discovered_models : [];
      const preview = models.slice(0, 4).map(m => `<span class="badge badge-neutral mono">${escapeHtml(m.display_name || m.remote_model_id)}</span>`).join('');
      const extra = models.length > 4 ? `<span class="badge badge-neutral mono">+${models.length - 4}</span>` : '';
      return `
        <div class="trap-strip" style="background:${statusColor}flex-direction:column;gap:6px;">
          <div class="flex-between" style="width:100%;flex-wrap:wrap;gap:6px;">
            <div class="flex-row" style="gap:6px;">
              <strong>${res.ok ? 'نجح الفحص' : 'تعذر التحقق'}${res.http_status ? ` (HTTP ${res.http_status})` : ''}</strong>
              ${modeBadge}
            </div>
            <span class="mono text-xs">${res.latency_ms} ms</span>
          </div>
          <div class="text-xs">${escapeHtml(res.message_ar)}</div>
          ${models.length ? `<div class="flex-row" style="flex-wrap:wrap;gap:4px;margin-top:2px;">${preview}${extra}</div>` : ''}
        </div>
      `;
    }

    function openKeyModal(providerId = null, editKeyId = null) {
      const ex = editKeyId ? getKey(editKeyId) : null;
      const spid = ex ? ex.providerId : (providerId || state.providers[0]?.id);
      const prov = getProvider(spid);
      const showWarn = !ex && prov && prov.multiKeyPolicy === 'prohibited' && getKeysForProvider(prov.id).length >= 1;
      const defBill = ex ? ex.billingType : (prov && prov.billingMode === 'paid' ? 'paid' : 'free');
      const needsAccountId = prov && /\{(ID|ACCOUNT_ID)\}/.test(prov.baseUrl || '');
      let lastVerify = null;

      openModal(`
        <div class="modal-header"><h3 class="font-bold">${ex ? 'تخصيص وإدارة حدود المفتاح' : 'إضافة مفتاح API جديد'}</h3><button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button></div>
        <div class="modal-body">
          ${showWarn ? `<div class="trap-strip" style="background:var(--danger-soft);border-color:var(--danger-border);color:var(--danger-text);"><strong>تنبيه:</strong> ${escapeHtml(prov.multiKeyNote)}</div>` : ''}
          ${needsAccountId ? `<div class="trap-strip"><strong>صيغة المفتاح لهذا المزوّد:</strong> أدخل <span class="mono">ACCOUNT_ID:API_TOKEN</span> — يُستبدل {ID} في الرابط تلقائياً عند الفحص والاستخدام.</div>` : ''}
          <div class="form-grid">
            <div class="form-field full"><label class="form-label">مزوّد الخدمة</label><select class="select" id="mKeyProv" ${ex ? 'disabled' : ''}>${state.providers.map(p => `<option value="${escapeHtml(p.id)}" ${p.id === spid ? 'selected' : ''}>${escapeHtml(p.name)}</option>`).join('')}</select></div>
            <div class="form-field"><label class="form-label">اسم المفتاح</label><input class="input" id="mKeyName" value="${escapeHtml(ex?.name || '')}" placeholder="مثلاً: مفتاح OpenAI 50K" /></div>
            <div class="form-field"><label class="form-label">الوسم</label><select class="select" id="mKeyBilling"><option value="free" ${defBill === 'free' ? 'selected' : ''}>مجاني (حماية $0.00 إجبارية)</option><option value="paid" ${defBill === 'paid' ? 'selected' : ''}>مدفوع (تخصيص كامل للحدود)</option></select></div>
            <div class="form-field full">
              <div class="flex-between" style="margin-bottom:4px;">
                <label class="form-label" style="margin:0;">مفتاح API</label>
                <button type="button" class="btn btn-xs btn-free" id="btnVerifyKeyNow"><i data-lucide="radar" width="12" height="12"></i> <span>فحص الصلاحية وجلب النماذج</span></button>
              </div>
              <input class="input mono" id="mKeySecret" value="${escapeHtml(ex?.secretMasked || '')}" placeholder="sk-... / AIza... / gsk_..." />
            </div>
            <div class="form-field full hidden" id="keyVerifyBox"></div>
            <div class="form-field"><label class="form-label">حد الطلبات اليومي (RPD)</label><input class="input mono" type="number" id="mKeyRpd" value="${ex?.rpdLimit ?? getSafeDefaultRpd(prov)}" /></div>
            <div class="form-field"><label class="form-label">حد التوكنات/دقيقة (TPM)</label><input class="input mono" type="number" id="mKeyTpm" value="${ex?.tpmLimit ?? 50000}" /></div>
          </div>
          <div id="freeGuardBox" class="safe-strip ${defBill === 'paid' ? 'hidden' : ''}"><i data-lucide="shield-check" width="16" height="16" style="flex-shrink:0;"></i><span>حماية $0.00 مفعّلة: يتوقف المفتاح المجاني تلقائياً قبل استنفاد الحصة ولا يُخصم أي سنت.</span></div>
          <div class="stack-sm" id="modelLimitsBox" style="background:var(--bg-rail);border:1px solid var(--border-hairline);padding:12px;border-radius:var(--r-md);">
            <div class="flex-between">
              <div>
                <div class="font-bold text-xs">حدود خاصة لكل نموذج (اختياري)</div>
                <div class="text-xs text-muted">بعض المزودين (مثل قوقل) تمنح كل نموذج حصة يومية منفصلة على نفس المفتاح — حدّدها هنا ليُفحص كل نموذج ويتوقف ويُبدَّل باستقلالية.</div>
              </div>
              <button type="button" class="btn btn-xs btn-primary" id="btnAddModelLimit"><i data-lucide="plus" width="12" height="12"></i> حد لنموذج</button>
            </div>
            <div class="stack-xs" id="modelLimitsRows"></div>
          </div>
          <div id="paidControlsBox" class="stack-sm ${defBill === 'free' ? 'hidden' : ''}" style="background:var(--paid-soft);border:1px solid var(--paid-border);padding:12px;border-radius:var(--r-md);">
            <div class="font-bold text-xs" style="color:var(--paid-text);">إدارة حدود المفتاح المدفوع</div>
            <div class="form-grid">
              <div class="form-field"><label class="form-label">السقف الشهري ($)</label><input class="input mono" type="number" step="0.5" id="mKeyMonthUsd" value="${ex?.monthlyBudgetUsd ?? 20}" /></div>
              <div class="form-field"><label class="form-label">السقف اليومي ($)</label><input class="input mono" type="number" step="0.5" id="mKeyDayUsd" value="${ex?.dailyBudgetUsd ?? 2}" /></div>
              <div class="form-field"><label class="form-label">سعر المدخلات ($/1M)</label><input class="input mono" type="number" step="0.1" id="mKeyInPrice" value="${ex?.inputPricePer1M ?? 2.5}" /></div>
              <div class="form-field"><label class="form-label">سعر المخرجات ($/1M)</label><input class="input mono" type="number" step="0.1" id="mKeyOutPrice" value="${ex?.outputPricePer1M ?? 10}" /></div>
              <div class="form-field full"><label class="form-label">الإجراء عند بلوغ السقف</label><select class="select" id="mKeyCapAction"><option value="stop_and_failover" ${ex?.capAction !== 'warn_only' ? 'selected' : ''}>إيقاف صلب والتبديل تلقائياً للنموذج التالي</option><option value="warn_only" ${ex?.capAction === 'warn_only' ? 'selected' : ''}>تنبيه فقط مع استمرار العمل</option></select></div>
            </div>
          </div>
        </div>
        <div class="modal-footer"><button class="btn" data-action="close-modal">إلغاء</button><button class="btn btn-primary" id="btnSaveKey">فحص وحفظ</button></div>
      `);
      const billSel = document.getElementById('mKeyBilling');
      const verifyBtn = document.getElementById('btnVerifyKeyNow');
      const verifyBox = document.getElementById('keyVerifyBox');
      const saveBtn = document.getElementById('btnSaveKey');

      // --- Per-model limits editor -------------------------------------------
      // tempLimits: { [modelId]: { rpmLimit, rpdLimit, tpmLimit, tpdLimit } }
      const tempLimits = {};
      Object.entries(ex?.modelLimits || {}).forEach(([mid, m]) => {
        if (m.rpmLimit || m.rpdLimit || m.tpmLimit || m.tpdLimit) {
          tempLimits[mid] = { rpmLimit: m.rpmLimit, rpdLimit: m.rpdLimit, tpmLimit: m.tpmLimit, tpdLimit: m.tpdLimit };
        }
      });
      const limitsRows = document.getElementById('modelLimitsRows');
      function drawModelLimits() {
        const entries = Object.entries(tempLimits);
        limitsRows.innerHTML = entries.length ? entries.map(([mid, m]) => `
          <div class="key-item" data-ml-row="${escapeHtml(mid)}">
            <div class="flex-row" style="gap:6px;flex:1;min-width:0;">
              <input class="input mono" style="flex:1;" data-ml-id="${escapeHtml(mid)}" value="${escapeHtml(mid)} placeholder="gemini-3.8-flash" />
              <input class="input mono" style="width:86px;" type="number" min="1" data-ml-rpd="${escapeHtml(mid)}" value="${m.rpdLimit ?? ''}" placeholder="RPD" title="حد الطلبات اليومي لهذا النموذج" />
              <input class="input mono" style="width:86px;" type="number" min="1000" data-ml-tpd="${escapeHtml(mid)}" value="${m.tpdLimit ?? ''}" placeholder="TPD" title="حد التوكنات اليومي لهذا النموذج" />
              <input class="input mono" style="width:86px;" type="number" min="1" data-ml-rpm="${escapeHtml(mid)}" value="${m.rpmLimit ?? ''}" placeholder="RPM" title="حد الطلبات/دقيقة لهذا النموذج" />
            </div>
            <button type="button" class="btn btn-icon-sm btn-danger" data-ml-remove="${escapeHtml(mid)}" title="إزالة"><i data-lucide="trash-2" width="12" height="12"></i></button>
          </div>
        `).join('') : `<div class="text-xs text-muted">لا توجد حدود نموذجية — تُطبق حدود المفتاح على كل النماذج.</div>`;
        if (window.lucide) lucide.createIcons();
        limitsRows.querySelectorAll('[data-ml-remove]').forEach(b => b.addEventListener('click', () => {
          delete tempLimits[b.dataset.mlRemove];
          drawModelLimits();
        }));
        limitsRows.querySelectorAll('[data-ml-id]').forEach(inp => inp.addEventListener('change', () => {
          const oldId = inp.dataset.mlId;
          const newId = inp.value.trim();
          if (!newId || newId === oldId) return;
          const cur = tempLimits[oldId] || { rpmLimit: null, rpdLimit: null, tpmLimit: null, tpdLimit: null };
          delete tempLimits[oldId];
          tempLimits[newId] = cur;
          drawModelLimits();
        }));
        limitsRows.querySelectorAll('[data-ml-rpd]').forEach(inp => inp.addEventListener('input', () => {
          const id = inp.dataset.mlRpd;
          if (!tempLimits[id]) return;
          tempLimits[id].rpdLimit = inp.value ? Number(inp.value) : null;
        }));
        limitsRows.querySelectorAll('[data-ml-tpd]').forEach(inp => inp.addEventListener('input', () => {
          const id = inp.dataset.mlTpd;
          if (!tempLimits[id]) return;
          tempLimits[id].tpdLimit = inp.value ? Number(inp.value) : null;
        }));
        limitsRows.querySelectorAll('[data-ml-rpm]').forEach(inp => inp.addEventListener('input', () => {
          const id = inp.dataset.mlRpm;
          if (!tempLimits[id]) return;
          tempLimits[id].rpmLimit = inp.value ? Number(inp.value) : null;
        }));
      }
      drawModelLimits();
      document.getElementById('btnAddModelLimit').addEventListener('click', () => {
        let n = 1;
        while (tempLimits[`model-${n}`]) n++;
        tempLimits[`model-${n}`] = { rpmLimit: null, rpdLimit: null, tpmLimit: null, tpdLimit: null };
        drawModelLimits();
        const first = limitsRows.querySelector('input[data-ml-id]');
        if (first) first.focus();
      });
      // -----------------------------------------------------------------------

      billSel.addEventListener('change', () => {
        const isPaid = billSel.value === 'paid';
        document.getElementById('freeGuardBox').classList.toggle('hidden', isPaid);
        document.getElementById('paidControlsBox').classList.toggle('hidden', !isPaid);
      });

      document.getElementById('mKeySecret').addEventListener('input', () => {
        lastVerify = null;
        saveBtn.textContent = 'فحص وحفظ';
      });

      // Changing the provider invalidates any previous verification result.
      document.getElementById('mKeyProv').addEventListener('change', () => {
        lastVerify = null;
      });

      async function runKeyVerify() {
        const selectedProv = getProvider(document.getElementById('mKeyProv').value);
        const rawSec = document.getElementById('mKeySecret').value.trim();
        verifyBtn.disabled = true;
        saveBtn.disabled = true;
        verifyBox.classList.remove('hidden');
        verifyBox.innerHTML = `<div class="trap-strip" style="background:var(--accent-soft);border-color:var(--accent-border);color:var(--ink-primary);">جاري الاتصال بنقطة <span class="mono">/v1/models</span> وفحص صلاحية المفتاح...</div>`;
        lastVerify = await verifyAndDiscoverModelsBridge(selectedProv, rawSec);
        lastVerify = { ...lastVerify, verifiedSecret: rawSec };
        verifyBox.innerHTML = renderVerifyResultHtml(lastVerify);
        verifyBtn.disabled = false;
        saveBtn.disabled = false;
        return lastVerify;
      }

      verifyBtn.addEventListener('click', () => { runKeyVerify(); });

      saveBtn.addEventListener('click', async () => {
        const name = document.getElementById('mKeyName').value.trim();
        if (!name) { showToast('يرجى تسمية المفتاح'); return; }
        const rawSec = document.getElementById('mKeySecret').value.trim();
        // A secret that still carries the masked placeholder ("...") means
        // "keep the existing secret" when editing — nothing to verify.
        const secretUnchanged = !rawSec || rawSec.includes('...');

        if (!ex && !rawSec) {
          showToast('الصق مفتاح API أولاً ثم افحصه قبل الحفظ');
          return;
        }

        // Strict gate: a real secret may only be saved after a live verification
        // of that exact secret. Invalid keys are hard-blocked; providers whose API
        // has no /models route (audio/search/Cloudflare-style REST) are allowed
        // with a warning since validity cannot be auto-confirmed.
        if (!secretUnchanged) {
          if (!lastVerify || lastVerify.verifiedSecret !== rawSec) {
            const res = await runKeyVerify();
            if (!res.ok && res.status !== 'endpoint_not_found') {
              showToast(res.status === 'invalid_key'
                ? 'المفتاح غير صالح — لن يُحفظ. صحّحه ثم أعد الفحص.'
                : 'تعذر التحقق من المفتاح — لن يُحفظ. تحقق من الاتصال وأعد الفحص.', 'error');
              return;
            }
            if (!res.ok) {
              showToast('حفظنا المفتاح دون تأكيد آلي: هذا الرابط لا يدعم /models — أضف أسماء النماذج يدوياً من لوحة المزوّد.', 'info');
            }
          } else if (!lastVerify.ok && lastVerify.status !== 'endpoint_not_found') {
            showToast('المفتاح الحالي لم يجتز الفحص — صحّحه وأعد الفحص قبل الحفظ.', 'error');
            return;
          }
        }

        const billingType = billSel.value;
        // Keep the existing mask when the secret is unchanged; never store a fake one.
        const secretMasked = secretUnchanged
          ? (ex ? ex.secretMasked : '')
          : (rawSec.length > 10 ? rawSec.slice(0, 6) + '...' + rawSec.slice(-4) : rawSec);
        const rpdLimit = Math.max(1, Number(document.getElementById('mKeyRpd').value) || 500);
        const tpmLimit = Math.max(1000, Number(document.getElementById('mKeyTpm').value) || 50000);
        const monthlyBudgetUsd = billingType === 'paid' ? Math.max(0.5, Number(document.getElementById('mKeyMonthUsd').value) || 20) : 0;
        const dailyBudgetUsd = billingType === 'paid' ? Math.max(0.1, Number(document.getElementById('mKeyDayUsd').value) || 2) : 0;
        const inputPricePer1M = billingType === 'paid' ? Math.max(0, Number(document.getElementById('mKeyInPrice').value) || 0) : 0;
        const outputPricePer1M = billingType === 'paid' ? Math.max(0, Number(document.getElementById('mKeyOutPrice').value) || 0) : 0;
        const capAction = billingType === 'paid' ? document.getElementById('mKeyCapAction').value : 'stop_and_failover';
        const measuredLatency = lastVerify?.latency_ms || ex?.latencyMs || 260;

        // Collect per-model limits (drop placeholder rows with nothing set).
        const modelLimits = {};
        Object.entries(tempLimits).forEach(([mid, m]) => {
          if (mid && !mid.startsWith('model-') && (m.rpdLimit || m.tpdLimit || m.rpmLimit || m.tpmLimit)) {
            modelLimits[mid] = m;
          }
        });

        if (ex) {
          Object.assign(ex, { name, billingType, secretMasked, rpdLimit, tpmLimit, monthlyBudgetUsd, dailyBudgetUsd, inputPricePer1M, outputPricePer1M, capAction, zeroChargeGuard: billingType === 'free', latencyMs: measuredLatency, modelLimits });
          syncKeyToTauri(ex, rawSec);
          showToast('تم تحديث المفتاح');
        } else {
          const addedKey = {
            id: 'k-' + Date.now(), providerId: document.getElementById('mKeyProv').value, name, billingType, secretMasked,
            status: lastVerify?.status === 'rate_limited' ? 'rate_limited' : 'active',
            zeroChargeGuard: billingType === 'free', rpmLimit: 30, tpmLimit, rpdLimit, usedRpd: 0, usedTokens: 0,
            monthlyBudgetUsd, dailyBudgetUsd, spentUsd: 0, inputPricePer1M, outputPricePer1M, capAction,
            resetLabel: billingType === 'paid' ? `شهري ($${monthlyBudgetUsd})` : 'يومي ($0)',
            latencyMs: measuredLatency,
            modelLimits
          };
          state.keys.push(addedKey);
          syncKeyToTauri(addedKey, rawSec);
          const extraMsg = lastVerify?.addedCount ? ` (وتم جلب ${lastVerify.addedCount} نموذج جديد)` : '';
          showToast(`تمت إضافة «${name}»${extraMsg}`);
        }
        closeModal(); renderAll();
      });
    }

    function openProtocolModal(providerId) {
      const p = getProvider(providerId);
      if (!p) return;
      const cur = p.protocol || 'openai';
      openModal(`
        <div class="modal-header"><h3 class="font-bold">بروتوكول الاتصال — ${escapeHtml(p.name)}</h3><button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button></div>
        <div class="modal-body">
          <div class="form-grid">
            <div class="form-field"><label class="form-label">البروتوكول</label><select class="select" id="mProtoSel">
              <option value="openai" ${cur === 'openai' ? 'selected' : ''}>متوافق OpenAI (Bearer + /chat/completions)</option>
              <option value="anthropic" ${cur === 'anthropic' ? 'selected' : ''}>Anthropic أصلي (x-api-key + /v1/messages)</option>
              <option value="gemini" ${cur === 'gemini' ? 'selected' : ''}>Gemini أصلي (x-goog-api-key + generateContent)</option>
            </select></div>
            <div class="form-field"><label class="form-label">Base URL (يُستخدم كما هو مع مسار البروتوكول)</label><input class="input mono" id="mProtoUrl" value="${escapeHtml(p.baseUrl || '')}" /></div>
          </div>
          <p class="text-xs text-muted" style="margin-top:10px;">التطبيقات المتصلة تتحدث دائماً بصيغة OpenAI مع البروكسي، وهو يترجم تلقائياً للبروتوكول الأصلي للمزوّد. للبروتوكولات الأصلية يجب أن يشير Base URL إلى جذر واجهة المزوّد (بدون <span class="mono">/v1</span> أو <span class="mono">/openai</span>).</p>
        </div>
        <div class="modal-footer"><button class="btn btn-ghost" data-action="close-modal">إلغاء</button><button class="btn btn-primary" id="btnSaveProtocol" data-action="save-protocol" data-provider-id="${escapeHtml(p.id)}">حفظ البروتوكول</button></div>
      `);
    }

    function openAddProviderModal(mode = 'free') {      openModal(`
        <div class="modal-header"><h3 class="font-bold">${mode === 'paid' ? 'إضافة مزود مدفوع' : 'إضافة مزوّد جديدة'}</h3><button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button></div>
        <div class="modal-body">
          ${mode === 'paid' ? `<div class="chip-group">${PAID_TEMPLATES.map((t, i) => `<button type="button" class="chip" data-tpl="${i}">${escapeHtml(t.name)}</button>`).join('')}</div>` : ''}
          <div class="form-grid">
            <div class="form-field"><label class="form-label">اسم المزود</label><input class="input" id="mProvName" placeholder="مثلاً: OpenAI Developer" /></div>
            <div class="form-field"><label class="form-label">التصنيف</label><select class="select" id="mProvReq"><option value="paid" ${mode === 'paid' ? 'selected' : ''}>مزود مدفوع</option><option value="no_card" ${mode === 'free' ? 'selected' : ''}>مجاني بدون بطاقة</option><option value="card_required">مجاني ببطاقة (إجراء آمن)</option><option value="custom_terms">شروط مخصصة</option><option value="geo_restricted">مقيّد جغرافياً</option></select></div>
            <div class="form-field full"><label class="form-label">Base URL</label><input class="input mono" id="mProvUrl" placeholder="https://api.example.com/v1" /></div>
            <div class="form-field"><label class="form-label">بروتوكول المنبع</label><select class="select" id="mProvProtocol">
              <option value="openai" selected>متوافق OpenAI (الافتراضي)</option>
              <option value="anthropic">Anthropic أصلي (/v1/messages)</option>
              <option value="gemini">Gemini أصلي (generateContent)</option>
            </select></div>
            <div class="form-field full"><label class="form-label">النماذج (بفاصلة)</label><input class="input mono" id="mProvModels" placeholder="model-a, model-b" /></div>
          </div>
        </div>
        <div class="modal-footer"><button class="btn" data-action="close-modal">إلغاء</button><button class="btn btn-primary" id="btnSaveProv">إضافة</button></div>
      `);
      document.querySelectorAll('[data-tpl]').forEach(b => b.addEventListener('click', () => {
        const t = PAID_TEMPLATES[Number(b.dataset.tpl)];
        document.getElementById('mProvName').value = t.name;
        document.getElementById('mProvUrl').value = t.baseUrl;
        document.getElementById('mProvModels').value = t.models;
      }));
      document.getElementById('btnSaveProv').addEventListener('click', () => {
        const name = document.getElementById('mProvName').value.trim();
        if (!name) { showToast('يرجى إدخال اسم المزود'); return; }
        const reqType = document.getElementById('mProvReq').value;
        const models = (document.getElementById('mProvModels').value.trim() || 'custom-model').split(',').map(s => s.trim()).filter(Boolean).map(m => ({ id: m.toLowerCase().replace(/\s+/g, '-'), name: m, caps: ['text', 'code'], ctx: '128K' }));
        const newProv = { id: 'p-c-' + Date.now(), name, category: 'llm', billingMode: reqType === 'paid' ? 'paid' : 'free', reqType, multiKeyPolicy: 'allowed', multiKeyNote: 'يدعم تعدد المفاتيح.', quotaSummary: 'مخصص حسب إعداداتك', reqDetails: 'جهة مضافة بواسطة المستخدم.', safeProcedure: 'توقف صلب تلقائي عند بلوغ الحد المخصص.', traps: [], baseUrl: document.getElementById('mProvUrl').value.trim() || 'https://api.custom.dev/v1', protocol: document.getElementById('mProvProtocol')?.value || 'openai', privacyNoTrain: true, models };
        state.providers.unshift(newProv);
        syncProviderToTauri(newProv);
        closeModal(); state.activeTab = 'providers'; renderAll(); showToast(`تمت إضافة «${name}»`);
      });
    }

    function openOnboardingWizard() {
      let step = 1;
      let pickedPid = 'p-google';
      let createdKey = null;
      let rawEnteredSecret = '';
      let lastVerifyRes = null;
      let testPassed = false;
      const starterPids = ['p-google', 'p-groq', 'p-openrouter'];

      function drawWizard() {
        const prov = getProvider(pickedPid) || state.providers[0];
        const linkMeta = PROVIDER_LINKS[pickedPid] || { url: prov.baseUrl, step: 'انسخ مفتاح API المجاني من لوحة المزوّد.' };

        const stepperHtml = [
          { n: 1, title: 'اختر مزوّداً مجانياً' },
          { n: 2, title: 'أضف وافحص المفتاح' },
          { n: 3, title: 'جرّبه فوراً' }
        ].map(st => `
          <div class="flex-row" style="gap:6px;flex:1;min-width:110px;">
            <span class="rank-box mono" style="width:26px;height:26px;font-size:12px;${step === st.n ? 'background:var(--lime);border-color:var(--lime);color:var(--lime-ink);font-weight:800;' : step > st.n ? 'background:var(--free);border-color:var(--free);color:#051b11;' : ''}">${step > st.n ? '✓' : st.n}</span>
            <span class="text-xs ${step === st.n ? 'font-bold' : 'text-muted'}">${st.title}</span>
          </div>
        `).join('');

        let bodyHtml = '';
        if (step === 1) {
          bodyHtml = `
            <div class="text-sm text-sec">اختر أحد أفضل المزوّدين المجانيين بالكامل (بدون بطاقة بنكية) للبدء خلال دقيقة واحدة:</div>
            <div class="stack-sm">
              ${starterPids.map(pid => {
                const p = getProvider(pid);
                if (!p) return '';
                const lm = PROVIDER_LINKS[pid];
                const isSel = pid === pickedPid;
                return `
                  <div class="surface" style="padding:12px 14px;cursor:pointer;border-color:${isSel ? 'var(--accent-border)' : 'var(--border-hairline)'};background:${isSel ? 'var(--accent-soft)' : 'var(--bg-surface-2)'};" data-wiz-pick="${pid}">
                    <div class="flex-between">
                      <div class="flex-row" style="gap:8px;">
                        <span class="font-bold text-sm">${escapeHtml(p.name)}</span>
                        <span class="badge badge-free">مجاني بدون بطاقة</span>
                      </div>
                      <a class="btn btn-xs" href="${lm.url}" target="_blank" rel="noopener noreferrer" style="text-decoration:none;" data-wiz-link="1">
                        <span>احصل على المفتاح</span>
                        <i data-lucide="external-link" width="11" height="11"></i>
                      </a>
                    </div>
                    <div class="text-xs text-sec" style="margin-top:4px;">${escapeHtml(lm.step)}</div>
                  </div>
                `;
              }).join('')}
            </div>
            <div class="modal-footer" style="padding:10px 0 0;border-top:1px solid var(--border-hairline);">
              <button class="btn" data-action="close-modal">لاحقاً</button>
              <button class="btn btn-primary" id="wizNext1">التالي: إضافة المفتاح <i data-lucide="arrow-left" width="14" height="14"></i></button>
            </div>
          `;
        } else if (step === 2) {
          bodyHtml = `
            <div class="safe-strip">
              <i data-lucide="shield-check" width="16" height="16" style="flex-shrink:0;margin-top:2px;"></i>
              <span><strong>حماية $0.00 مفعّلة تلقائياً:</strong> هذا المفتاح موسوم بـ «مجاني» ويُفحص فوراً عبر <span class="mono">/v1/models</span> قبل تفعيله.</span>
            </div>
            <div class="form-grid">
              <div class="form-field full">
                <label class="form-label">المزوّد المختار</label>
                <div class="flex-between" style="background:var(--bg-rail);border:1px solid var(--border-hairline);padding:8px 12px;border-radius:var(--r-sm);">
                  <span class="font-bold text-sm">${escapeHtml(prov.name)}</span>
                  <a class="btn btn-xs btn-free" href="${linkMeta.url}" target="_blank" rel="noopener noreferrer" style="text-decoration:none;">فتح صفحة المفتاح <i data-lucide="external-link" width="11" height="11"></i></a>
                </div>
              </div>
              <div class="form-field full">
                <label class="form-label">اسم المفتاح</label>
                <input class="input" id="wizKeyName" value="مفتاح ${escapeHtml(prov.name.split(' ')[0])} المجاني" />
              </div>
              <div class="form-field full">
                <label class="form-label">الصق مفتاح الـ API هنا (أو اتركه فارغاً لتجربة المعاينة)</label>
                <input class="input mono" type="password" id="wizKeySecret" value="${escapeHtml(rawEnteredSecret)}" placeholder="AIza... / gsk_... / sk-or-..." />
              </div>
              <div class="form-field full ${lastVerifyRes ? '' : 'hidden'}" id="wizVerifyBox">${lastVerifyRes ? renderVerifyResultHtml(lastVerifyRes) : ''}</div>
            </div>
            <div class="modal-footer" style="padding:10px 0 0;border-top:1px solid var(--border-hairline);justify-content:space-between;">
              <button class="btn" id="wizBack2">السابق</button>
              <button class="btn btn-primary" id="wizSave2">فحص وحفظ وتفعيل المفتاح <i data-lucide="arrow-left" width="14" height="14"></i></button>
            </div>
          `;
        } else {
          const m = prov.models[0];
          const discoveredCount = lastVerifyRes?.discovered_models?.length || prov.models.length;
          bodyHtml = `
            <div class="surface" style="background:var(--bg-surface-2);padding:14px;display:flex;flex-direction:column;gap:10px;">
              <div class="flex-between">
                <div>
                  <div class="font-bold text-sm">تم ربط «${escapeHtml(createdKey?.name || '')}» بنجاح</div>
                  <div class="text-xs text-sec">المزوّد: ${escapeHtml(prov.name)} · النماذج المتاحة: ${discoveredCount} · النموذج النشط: ${escapeHtml(m?.name || 'Default')}</div>
                </div>
                <span class="badge badge-free">مجاني ($0.00)</span>
              </div>
              ${lastVerifyRes ? renderVerifyResultHtml(lastVerifyRes) : ''}
              <button class="btn btn-free" id="wizRunTest" style="width:100%;">
                <i data-lucide="play" width="14" height="14"></i>
                <span>${testPassed ? 'إعادة فحص الاتصال الحي الآن' : 'فحص الاتصال الحي والتأكد من الجاهزية'}</span>
              </button>
              ${testPassed ? `
                <div class="safe-strip" style="flex-direction:column;gap:4px;">
                  <div class="flex-between" style="width:100%;">
                    <strong>${lastVerifyRes?.ok ? 'استجابة ناجحة' : 'نتيجة الفحص'} ${lastVerifyRes?.http_status ? `(${lastVerifyRes.http_status})` : ''}</strong>
                    <span class="mono text-xs">${lastVerifyRes?.latency_ms ?? 215} ms · التكلفة: $0.00</span>
                  </div>
                  <span class="text-xs">«موجّه الذكاء المحلي جاهز للعمل عبر ${escapeHtml(m?.name || prov.name)} بحماية 0 سنت.»</span>
                </div>
              ` : ''}
            </div>
            <div class="stack-xs">
              <div class="text-xs font-bold text-sec">رابط الربط الجاهز لتطبيقاتك (OpenCode / Claude Code / ComfyUI):</div>
              <div class="flex-between" style="background:var(--bg-rail);border:1px solid var(--border-hairline);padding:8px 12px;border-radius:var(--r-sm);">
                <span class="mono text-xs" style="color:var(--accent);">${escapeHtml(activeProxyBaseUrl)}</span>
                <button class="btn btn-xs" data-action="copy-text" data-text="${escapeHtml(activeProxyBaseUrl)}"><i data-lucide="copy" width="12" height="12"></i> نسخ</button>
              </div>
            </div>
            <div class="modal-footer" style="padding:10px 0 0;border-top:1px solid var(--border-hairline);">
              <button class="btn btn-primary" data-action="close-modal">ابدأ استخدام التطبيق</button>
            </div>
          `;
        }

        openModal(`
          <div class="modal-header">
            <div class="flex-row" style="gap:8px;"><i data-lucide="sparkles" width="17" height="17" style="color:var(--free-text)"></i><h3 class="font-bold">معالج البدء السريع (60 ثانية)</h3></div>
            <button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button>
          </div>
          <div class="modal-body">
            <div class="flex-row" style="background:var(--bg-rail);border:1px solid var(--border-hairline);padding:10px 12px;border-radius:var(--r-md);">${stepperHtml}</div>
            ${bodyHtml}
          </div>
        `);

        if (step === 1) {
          document.querySelectorAll('[data-wiz-pick]').forEach(card => {
            card.addEventListener('click', (e) => {
              if (e.target.closest('[data-wiz-link]')) return;
              pickedPid = card.dataset.wizPick;
              lastVerifyRes = null;
              drawWizard();
            });
          });
          document.getElementById('wizNext1').addEventListener('click', () => { step = 2; drawWizard(); });
        } else if (step === 2) {
          document.getElementById('wizBack2').addEventListener('click', () => { step = 1; drawWizard(); });
          document.getElementById('wizSave2').addEventListener('click', async () => {
            const btn = document.getElementById('wizSave2');
            const vBox = document.getElementById('wizVerifyBox');
            const name = document.getElementById('wizKeyName').value.trim() || `مفتاح ${prov.name} المجاني`;
            rawEnteredSecret = document.getElementById('wizKeySecret').value.trim();

            btn.disabled = true;
            btn.textContent = 'جاري الفحص عبر /v1/models...';
            vBox.classList.remove('hidden');
            vBox.innerHTML = `<div class="trap-strip" style="background:var(--accent-soft);border-color:var(--accent-border);color:var(--ink-primary);">جاري فحص صلاحية المفتاح وجلب النماذج المتاحة...</div>`;

            lastVerifyRes = await verifyAndDiscoverModelsBridge(prov, rawEnteredSecret);
            if (hasTauriInvoke() && !rawEnteredSecret) {
              vBox.innerHTML = renderVerifyResultHtml(lastVerifyRes);
              btn.disabled = false;
              btn.innerHTML = 'إعادة الفحص والحفظ <i data-lucide="arrow-left" width="14" height="14"></i>';
              if (window.lucide) lucide.createIcons();
              showToast('الصق مفتاح API من لوحة المزوّد أولاً — لا يمكن الحفظ بمفتاح فارغ داخل تطبيق سطح المكتب.', 'error');
              return;
            }
            if (!lastVerifyRes.ok && rawEnteredSecret && lastVerifyRes.status !== 'endpoint_not_found') {
              vBox.innerHTML = renderVerifyResultHtml(lastVerifyRes);
              btn.disabled = false;
              btn.innerHTML = 'إعادة الفحص والحفظ <i data-lucide="arrow-left" width="14" height="14"></i>';
              if (window.lucide) lucide.createIcons();
              showToast(lastVerifyRes.status === 'invalid_key'
                ? 'المفتاح غير صالح — لن يُحفظ. صحّحه ثم أعد الفحص.'
                : 'تعذر التحقق من المفتاح — لن يُحفظ. تحقق من الاتصال وأعد المحاولة.', 'error');
              return;
            } else if (!lastVerifyRes.ok && rawEnteredSecret && lastVerifyRes.status === 'endpoint_not_found') {
              showToast('هذا الرابط لا يدعم /models — حُفظ المفتاح دون تأكيد آلي. أضف أسماء النماذج يدوياً.', 'info');
            }

            const secretMasked = rawEnteredSecret ? (rawEnteredSecret.length > 10 ? rawEnteredSecret.slice(0, 6) + '...' + rawEnteredSecret.slice(-4) : rawEnteredSecret) : 'free_demo...01A';
            const safeRpd = getSafeDefaultRpd(prov);
            const newKey = {
              id: 'k-wiz-' + Date.now(), providerId: prov.id, name, billingType: 'free', secretMasked,
              status: lastVerifyRes.status === 'rate_limited' ? 'rate_limited' : 'active',
              zeroChargeGuard: true, rpmLimit: 20, tpmLimit: 100000, rpdLimit: safeRpd, tpdLimit: 500000,
              usedRpd: 0, usedTokens: 0, monthlyBudgetUsd: 0, dailyBudgetUsd: 0, spentUsd: 0,
              inputPricePer1M: 0, outputPricePer1M: 0, capAction: 'stop_and_failover',
              resetLabel: 'يومي ($0 مضمون)', latencyMs: lastVerifyRes.latency_ms || 215
            };
            state.keys.unshift(newKey);
            try { await syncKeyToTauri(newKey, rawEnteredSecret); } catch (_e) {}
            if (prov.models[0]) {
              if (!state.lists.length) {
                const firstList = {
                  id: 'list-free-' + Date.now(), name: 'قائمتي المجانية', slug: 'free-daily',
                  desc: 'قائمة مجانية محمية بسقف $0.00.', requiredCaps: ['text'],
                  privacyOnly: false, noConsecutiveProvider: false, activeIndex: 0, failovers: 0,
                  items: [{ uid: 'wiz-' + Date.now(), providerId: prov.id, keyId: newKey.id, modelId: prov.models[0].id }]
                };
                state.lists.push(firstList);
                state.selectedListId = firstList.id;
                try { await syncListToTauri(firstList); } catch (_e) {}
              } else {
                state.lists[0].items.unshift({ uid: 'wiz-' + Date.now(), providerId: prov.id, keyId: newKey.id, modelId: prov.models[0].id });
                state.lists[0].activeIndex = 0;
                try { await syncListToTauri(state.lists[0]); } catch (_e) {}
              }
            }
            createdKey = newKey;
            renderAll();
            step = 3;
            drawWizard();
            showToast(`تم فحص وحفظ المفتاح «${name}» وإضافته لقائمتك النشطة`);
          });
        } else {
          document.getElementById('wizRunTest').addEventListener('click', async () => {
            const btn = document.getElementById('wizRunTest');
            btn.disabled = true;
            btn.textContent = 'جاري إرسال طلب الفحص...';
            lastVerifyRes = await verifyAndDiscoverModelsBridge(prov, rawEnteredSecret);
            if (lastVerifyRes && lastVerifyRes.ok) {
              if (createdKey && lastVerifyRes.latency_ms) {
                createdKey.latencyMs = lastVerifyRes.latency_ms;
              }
              testPassed = true;
              showToast('نجح فحص الاتصال بالمفتاح وجلب النماذج بنجاح', 'success');
            } else {
              testPassed = false;
              btn.disabled = false;
              btn.textContent = 'إعادة فحص الاتصال';
              showToast((lastVerifyRes && lastVerifyRes.message) || 'تعذر التحقق من المفتاح — راجع المفتاح والرابط.', 'error');
            }
            renderAll();
            drawWizard();
          });
        }
      }
      drawWizard();
    }



    async function openAboutDiagnosticsModal() {
      const tauriInvoke = (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function')
        ? window.__TAURI__.core.invoke
        : null;

      let diag = {
        app_version: '2.0.0',
        os: navigator.platform || 'browser',
        arch: 'web',
        active_port: activeProxyPort || 4040,
        proxy_base_url: activeProxyBaseUrl || 'http://127.0.0.1:4040/v1',
        db_path: 'وضع المعاينة في المتصفح (localStorage)',
        providers_count: state.providers.length,
        keys_count: state.keys.length,
        profiles_count: state.lists.length,
        autostart_enabled: false,
        offline_assets_bundled: true,
      };

      if (tauriInvoke) {
        try {
          const live = await tauriInvoke('get_diagnostics_info');
          if (live) diag = Object.assign(diag, live);
        } catch (_err) {}
      }

      const reportText = [
        `App: Local AI Quota Router v${diag.app_version}`,
        `Platform: ${diag.os} (${diag.arch})`,
        `Proxy: ${diag.proxy_base_url}`,
        `SQLite DB: ${diag.db_path}`,
        `Counts: providers=${diag.providers_count}, keys=${diag.keys_count}, profiles=${diag.profiles_count}`,
        `Autostart: ${diag.autostart_enabled ? 'enabled' : 'disabled'}`,
        `Offline Vendor Assets: ${diag.offline_assets_bundled ? '100% local' : 'cdn'}`
      ].join('\n');

      openModal(`
        <div class="modal-header">
          <div>
            <h2 class="modal-title">حول التطبيق والتشخيص</h2>
            <p class="text-xs text-muted">موجّه الذكاء المحلي · الإصدار <span class="mono">v${escapeHtml(diag.app_version)}</span></p>
          </div>
          <button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button>
        </div>
        <div class="modal-body stack-md">
          <div class="card" style="padding:14px;background:var(--bg-surface-2);border:1px solid var(--border-hairline);border-radius:14px;">
            <div class="flex-between" style="gap:12px;">
              <div>
                <div class="text-sm font-bold">التشغيل التلقائي مع بدء النظام</div>
                <div class="text-xs text-muted">يبدأ البروكسي المحلي في شريط المهام تلقائياً عند تشغيل الكمبيوتر</div>
              </div>
              <label style="display:inline-flex;align-items:center;gap:8px;cursor:pointer;">
                <input type="checkbox" id="chkAutostartToggle" ${diag.autostart_enabled ? 'checked' : ''} ${tauriInvoke ? '' : 'disabled'} style="width:18px;height:18px;accent-color:var(--accent);" />
                <span class="text-xs font-bold" id="lblAutostartState">${diag.autostart_enabled ? 'مفعّل' : 'متوقف'}</span>
              </label>
            </div>
            ${tauriInvoke ? '' : '<div class="text-xs text-muted" style="margin-top:6px;">متاح عند تشغيل تطبيق سطح المكتب (Tauri).</div>'}
          </div>

          <div class="stack-xs" style="font-size:12px;background:var(--bg-surface-2);border:1px solid var(--border-hairline);border-radius:14px;padding:14px;">
            <div class="flex-between"><span class="text-muted">الرابط المحلي النشط</span><span class="mono">${escapeHtml(diag.proxy_base_url)}</span></div>
            <div class="flex-between"><span class="text-muted">النظام والمعمارية</span><span class="mono">${escapeHtml(diag.os)} · ${escapeHtml(diag.arch)}</span></div>
            <div class="flex-between"><span class="text-muted">الأصول المحلية</span><span class="badge badge-free">100% دون إنترنت</span></div>
            <div class="flex-between"><span class="text-muted">السجلات</span><span class="mono">${diag.providers_count} مزوّد · ${diag.keys_count} مفاتيح · ${diag.profiles_count} قوائم</span></div>
            <div style="margin-top:6px;padding-top:8px;border-top:1px solid var(--border-hairline);">
              <div class="text-muted" style="margin-bottom:4px;">مسار قاعدة البيانات (SQLite)</div>
              <div class="mono text-xs" style="word-break:break-all;opacity:0.9;">${escapeHtml(diag.db_path)}</div>
            </div>
          </div>
        </div>
        <div class="modal-footer" style="justify-content:space-between;">
          <button class="btn btn-sm" id="btnCopyDiagReport"><i data-lucide="copy" width="13" height="13"></i> نسخ تقرير التشخيص</button>
          <div class="flex-row" style="gap:8px;">
            <button class="btn btn-sm" id="btnAboutCheckUpdate"><i data-lucide="refresh-cw" width="13" height="13"></i> التحقق من التحديثات</button>
            <button class="btn btn-primary btn-sm" data-action="close-modal">إغلاق</button>
          </div>
        </div>
      `);

      document.getElementById('chkAutostartToggle')?.addEventListener('change', async (ev) => {
        if (!tauriInvoke) return;
        const target = ev.target;
        const desired = Boolean(target.checked);
        try {
          const actual = await tauriInvoke('set_autostart_enabled', { enabled: desired });
          target.checked = Boolean(actual);
          const lbl = document.getElementById('lblAutostartState');
          if (lbl) lbl.textContent = actual ? 'مفعّل' : 'متوقف';
          showToast(actual ? 'تم تفعيل التشغيل التلقائي مع بدء النظام.' : 'تم إيقاف التشغيل التلقائي مع بدء النظام.', 'success');
        } catch (err) {
          target.checked = !desired;
          showToast(String(err), 'error');
        }
      });

      document.getElementById('btnCopyDiagReport')?.addEventListener('click', () => {
        navigator.clipboard?.writeText(reportText);
        showToast('تم نسخ تقرير التشخيص إلى الحافظة.', 'success');
      });

      document.getElementById('btnAboutCheckUpdate')?.addEventListener('click', () => {
        closeModal();
        checkAppUpdates();
      });
    }

    async function checkAppUpdates() {
      const tauriInvoke = (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function') ? window.__TAURI__.core.invoke : null;
      if (!tauriInvoke) {
        showToast('أنت تستعرض الواجهة من المتصفح — التحديث التلقائي يعمل داخل تطبيق سطح المكتب (الإصدار v2.0.0).', 'info');
        return;
      }
      showToast('جارٍ التحقق من وجود تحديثات جديدة...', 'info');
      try {
        const res = await tauriInvoke('check_for_app_update');
        if (res && res.available) {
          openModal(`
            <div class="modal-header">
              <div>
                <h2 class="modal-title">يتوفر تحديث جديد (${escapeHtml(res.latest_version || '')})</h2>
                <p class="text-xs text-muted">إصدارك الحالي: ${escapeHtml(res.current_version || '2.0.0')}</p>
              </div>
              <button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button>
            </div>
            <div class="modal-body stack-md">
              <div class="alert-box" style="background:var(--bg-surface-2);border:1px solid var(--border-hairline);padding:12px 14px;border-radius:12px;">
                <p class="text-sm">${escapeHtml(res.notes || 'تحسينات في الأداء والاستقرار وحماية الحصص المجانية.')}</p>
              </div>
            </div>
            <div class="modal-footer">
              <button class="btn" data-action="close-modal">لاحقاً</button>
              <button class="btn btn-primary" id="btnInstallUpdateNow">
                <i data-lucide="download" width="14" height="14"></i> تثبيت وإعادة التشغيل
              </button>
            </div>
          `);
          document.getElementById('btnInstallUpdateNow')?.addEventListener('click', async () => {
            showToast('جارٍ تنزيل التحديث وتثبيته...', 'info');
            try {
              await tauriInvoke('install_app_update');
            } catch (err) {
              showToast(String(err), 'error');
            }
          });
        } else {
          showToast((res && res.status_message) || 'تستخدم أحدث إصدار بالفعل.', 'success');
        }
      } catch (err) {
        showToast(String(err), 'error');
      }
    }

    function openBackupModal() {
      let mode = 'export';
      function drawBackup() {
        openModal(`
          <div class="modal-header">
            <h3 class="font-bold">تصدير واستيراد الإعدادات (JSON)</h3>
            <button class="btn btn-ghost btn-icon-sm" data-action="close-modal"><i data-lucide="x" width="16" height="16"></i></button>
          </div>
          <div class="modal-body">
            <div class="chip-group">
              <button class="chip" aria-pressed="${mode === 'export'}" data-bk-tab="export"><i data-lucide="download" width="13" height="13"></i> تصدير ملف JSON</button>
              <button class="chip" aria-pressed="${mode === 'import'}" data-bk-tab="import"><i data-lucide="upload" width="13" height="13"></i> استيراد ملف JSON</button>
            </div>

            ${mode === 'export' ? `
              <div class="stack-sm">
                <div class="text-xs text-sec">اختر الأقسام التي تريد تضمينها في ملف النسخ الاحتياطي:</div>
                <div class="surface" style="padding:12px;display:flex;flex-direction:column;gap:8px;">
                  <label class="flex-between text-sm" style="cursor:pointer;">
                    <span class="flex-row"><input type="checkbox" id="expLists" checked /> <span>القوائم وسلاسل التبديل</span></span>
                    <span class="badge badge-neutral mono">${state.lists.length}</span>
                  </label>
                  <label class="flex-between text-sm" style="cursor:pointer;">
                    <span class="flex-row"><input type="checkbox" id="expProviders" checked /> <span>مزوّدو الخدمة</span></span>
                    <span class="badge badge-neutral mono">${state.providers.length}</span>
                  </label>
                  <label class="flex-between text-sm" style="cursor:pointer;">
                    <span class="flex-row"><input type="checkbox" id="expKeys" checked /> <span>المفاتيح والحدود والميزانيات</span></span>
                    <span class="badge badge-neutral mono">${state.keys.length}</span>
                  </label>
                  <div style="height:1px;background:var(--border-hairline);margin:4px 0;"></div>
                  <label class="flex-row text-xs text-sec" style="cursor:pointer;">
                    <input type="checkbox" id="expMaskSecrets" checked />
                    <span>إخفاء رموز المفاتيح السرية عند التصدير (آمن للمشاركة)</span>
                  </label>
                  <label class="flex-row text-xs text-sec" style="cursor:pointer;">
                    <input type="checkbox" id="expEncrypt" />
                    <span>تشفير الملف بكلمة مرور (AES-256-GCM — يُستخدم حتى لو كانت الرموز ظاهرة)</span>
                  </label>
                  <div class="form-field" id="expPasswordBox" style="display:none;margin-top:4px;">
                    <label class="form-label">كلمة مرور التشفير (لا تُخزَّن أبداً — بدونها لا يمكن فك النسخة)</label>
                    <input type="password" class="input" id="expPassword" placeholder="كلمة مرور قوية" autocomplete="new-password" />
                  </div>
                </div>
                <div class="flex-row" style="justify-content:flex-end;margin-top:4px;">
                  <button class="btn btn-sm" id="btnCopyJson"><i data-lucide="copy" width="13" height="13"></i> نسخ JSON</button>
                  <button class="btn btn-sm btn-primary" id="btnDownloadJson"><i data-lucide="download" width="13" height="13"></i> تنزيل ملف JSON</button>
                </div>
              </div>
            ` : `
              <div class="stack-sm">
                <div class="text-xs text-sec">ارفع ملف JSON مُصدّر سابقاً أو الصق محتواه مباشرة، مع إمكانية الدمج أو الاستبدال الكامل (يدعم التراجع).</div>
                <label class="surface" style="padding:14px;border-style:dashed;border-color:var(--border-strong);text-align:center;cursor:pointer;display:flex;flex-direction:column;align-items:center;gap:6px;">
                  <i data-lucide="upload-cloud" width="22" height="22" style="color:var(--accent)"></i>
                  <span class="text-sm font-bold">اختر ملف JSON من جهازك</span>
                  <span class="text-xs text-muted" id="impFileName">لم يتم اختيار ملف بعد</span>
                  <input type="file" id="impFileInput" accept=".json,.enc,application/json" style="display:none;" />
                </label>
                <div class="form-field">
                  <label class="form-label">أو الصق كود JSON هنا مباشرة</label>
                  <textarea class="input mono" id="impJsonText" rows="5" placeholder='{"version": 1, "providers": [...], "keys": [...], "lists": [...]}' style="resize:vertical;"></textarea>
                </div>
                <div class="form-field">
                  <label class="form-label">طريقة الاستيراد</label>
                  <select class="select" id="impStrategy">
                    <option value="merge">دمج ذكي مع الإعدادات الحالية (يحافظ على الموجود ويضيف الجديد)</option>
                    <option value="replace">استبدال كامل للإعدادات (يمكن التراجع عنه)</option>
                  </select>
                </div>
                <div class="form-field" id="impPasswordBox" style="display:none;">
                  <label class="form-label">كلمة مرور فك التشفير</label>
                  <input type="password" class="input" id="impPassword" placeholder="كلمة المرور المستخدمة عند التصدير" autocomplete="off" />
                </div>
                <div id="impErrorBox" class="trap-strip hidden" style="background:var(--danger-soft);border-color:var(--danger-border);color:var(--danger-text);"></div>
                <div class="flex-row" style="justify-content:flex-end;margin-top:4px;">
                  <button class="btn btn-sm" data-action="close-modal">إلغاء</button>
                  <button class="btn btn-sm btn-primary" id="btnRunImport"><i data-lucide="check" width="13" height="13"></i> تنفيذ الاستيراد</button>
                </div>
              </div>
            `}
          </div>
        `);

        document.querySelectorAll('[data-bk-tab]').forEach(b => b.addEventListener('click', () => { mode = b.dataset.bkTab; drawBackup(); }));

        if (mode === 'export') {
          function buildPayload() {
            const incLists = document.getElementById('expLists').checked;
            const incProvs = document.getElementById('expProviders').checked;
            const incKeys = document.getElementById('expKeys').checked;
            const maskSec = document.getElementById('expMaskSecrets').checked;
            const payload = {
              app: 'local-ai-quota-router',
              version: 3,
              exportedAt: new Date().toISOString()
            };
            if (incProvs) payload.providers = state.providers;
            if (incKeys) payload.keys = state.keys.map(k => maskSec ? { ...k, secretMasked: '***MASKED***' } : k);
            if (incLists) payload.lists = state.lists;
            return JSON.stringify(payload, null, 2);
          }

          async function buildPayloadWithRust() {
            const incLists = document.getElementById('expLists').checked;
            const incProvs = document.getElementById('expProviders').checked;
            const incKeys = document.getElementById('expKeys').checked;
            const maskSec = document.getElementById('expMaskSecrets').checked;
            const useEnc = document.getElementById('expEncrypt')?.checked;
            const pass = useEnc ? (document.getElementById('expPassword')?.value || '') : '';
            if (useEnc && !pass) {
              showToast('أدخل كلمة مرور التشفير أولاً', true);
              return null;
            }
            if (hasTauriInvoke()) {
              try {
                const rustPayload = {
                  app: 'local-ai-quota-router',
                  version: 3,
                  exported_at: new Date().toISOString(),
                  providers: incProvs ? state.providers.map(toRustProvider) : [],
                  keys: incKeys ? state.keys.map(toRustKey) : [],
                  lists: incLists ? state.lists.map(toRustProfile) : []
                };
                return await window.__TAURI__.core.invoke('export_backup', {
                  payload: rustPayload,
                  maskSecrets: maskSec,
                  password: useEnc ? pass : null
                });
              } catch (_e) {}
            }
            if (useEnc) {
              showToast('تشفير النسخة متاح داخل التطبيق المكتبي فقط', true);
              return null;
            }
            return buildPayload();
          }

          document.getElementById('expEncrypt').addEventListener('change', (e) => {
            const box = document.getElementById('expPasswordBox');
            if (box) box.style.display = e.target.checked ? '' : 'none';
          });

          document.getElementById('btnCopyJson').addEventListener('click', async () => {
            const out = await buildPayloadWithRust();
            if (out == null) return;
            copyText(out);
          });

          document.getElementById('btnDownloadJson').addEventListener('click', async () => {
            const jsonStr = await buildPayloadWithRust();
            if (jsonStr == null) return;
            const isEnc = String(jsonStr).startsWith('AQR1:');
            const blob = new Blob([jsonStr], { type: isEnc ? 'application/octet-stream' : 'application/json;charset=utf-8' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `ai-router-backup-${new Date().toISOString().slice(0, 10)}${isEnc ? '.json.enc' : '.json'}`;
            document.body.appendChild(a);
            a.click();
            a.remove();
            setTimeout(() => URL.revokeObjectURL(url), 1000);
            showToast(isEnc ? 'تم تنزيل النسخة الاحتياطية المشفّرة' : 'تم تنزيل ملف النسخة الاحتياطية JSON');
          });
        } else {
          const fInp = document.getElementById('impFileInput');
          const txtArea = document.getElementById('impJsonText');
          const errBox = document.getElementById('impErrorBox');
          const passBox = document.getElementById('impPasswordBox');

          const toggleEncUi = () => {
            const isEnc = txtArea.value.trim().startsWith('AQR1:');
            if (passBox) passBox.style.display = isEnc ? '' : 'none';
          };

          fInp.addEventListener('change', (e) => {
            const file = e.target.files?.[0];
            if (!file) return;
            document.getElementById('impFileName').textContent = file.name;
            const reader = new FileReader();
            reader.onload = () => { txtArea.value = String(reader.result || ''); errBox.classList.add('hidden'); toggleEncUi(); };
            reader.readAsText(file);
          });

          txtArea.addEventListener('input', () => { errBox.classList.add('hidden'); toggleEncUi(); });

          document.getElementById('btnRunImport').addEventListener('click', async () => {
            let raw = txtArea.value.trim();
            if (!raw) {
              errBox.textContent = 'يرجى اختيار ملف JSON أو لصق محتواه أولاً.';
              errBox.classList.remove('hidden');
              return;
            }
            // Encrypted envelope: decrypt via Rust before parsing.
            if (raw.startsWith('AQR1:')) {
              if (!hasTauriInvoke()) {
                errBox.textContent = 'الملف مشفّر — فك التشفير متاح داخل التطبيق المكتبي فقط.';
                errBox.classList.remove('hidden');
                return;
              }
              const pass = document.getElementById('impPassword')?.value || '';
              if (!pass) {
                errBox.textContent = 'أدخل كلمة مرور فك التشفير.';
                errBox.classList.remove('hidden');
                return;
              }
              try {
                raw = (await window.__TAURI__.core.invoke('decrypt_backup', { data: raw, password: pass })).trim();
              } catch (err) {
                errBox.textContent = String(err).includes('كلمة المرور خاطئة')
                  ? 'كلمة المرور خاطئة أو الملف تالف.'
                  : 'تعذر فك تشفير الملف: ' + err;
                errBox.classList.remove('hidden');
                return;
              }
            }
            let parsed;
            try { parsed = JSON.parse(raw); } catch (err) {
              errBox.textContent = 'صيغة JSON غير صالحة — تأكد من سلامة الملف.';
              errBox.classList.remove('hidden');
              return;
            }
            if (!parsed || typeof parsed !== 'object' || (!Array.isArray(parsed.providers) && !Array.isArray(parsed.keys) && !Array.isArray(parsed.lists))) {
              errBox.textContent = 'الملف لا يحتوي على قوائم أو جهات أو مفاتيح صالحة للاستيراد.';
              errBox.classList.remove('hidden');
              return;
            }

            takeUndoSnapshot();
            const strategy = document.getElementById('impStrategy').value;
            let addedCount = 0;

            if (strategy === 'replace') {
              if (Array.isArray(parsed.providers)) { state.providers = parsed.providers; addedCount += parsed.providers.length; }
              if (Array.isArray(parsed.keys)) { state.keys = parsed.keys; addedCount += parsed.keys.length; }
              if (Array.isArray(parsed.lists)) { state.lists = parsed.lists; state.selectedListId = parsed.lists[0]?.id || null; addedCount += parsed.lists.length; }
            } else {
              const mergeArr = (target, incoming) => {
                if (!Array.isArray(incoming)) return;
                const existingIds = new Set(target.map(x => x.id));
                incoming.forEach(item => {
                  if (item && item.id && !existingIds.has(item.id)) {
                    target.push(item);
                    existingIds.add(item.id);
                    addedCount++;
                  }
                });
              };
              mergeArr(state.providers, parsed.providers);
              mergeArr(state.keys, parsed.keys);
              mergeArr(state.lists, parsed.lists);
            }

            if (hasTauriInvoke()) {
              (async () => {
                try {
                  for (const p of state.providers) {
                    if (state.keys.some(k => k.providerId === p.id)) await syncProviderToTauri(p);
                  }
                  for (const k of state.keys) await syncKeyToTauri(k, null);
                  for (const l of state.lists) await syncListToTauri(l);
                } catch (_e) {}
              })();
            }
            closeModal();
            renderAll();
            showToast(strategy === 'replace' ? `تم استبدال الإعدادات بنجاح (${addedCount} عنصر)` : `تم دمج ${addedCount} عنصر جديد بنجاح`, true);
          });
        }
      }
      drawBackup();
    }

    /* =========================================================================
       EVENTS, SIMULATIONS & SHORTCUTS
       ========================================================================= */
    function simulateFailover(listId) {
      const l = state.lists.find(x => x.id === listId);
      if (!l || l.items.length < 2) { showToast('أضف نموذجين على الأقل للتبديل'); return; }
      l.activeIndex = (l.activeIndex + 1) % l.items.length;
      l.failovers = (l.failovers || 0) + 1;
      const nxt = l.items[l.activeIndex];
      renderAll();
      showToast(`تم التبديل في «${l.name}» إلى ${getModelObj(nxt.providerId, nxt.modelId)?.name || nxt.modelId}`);
    }

    function simulateBurst() {
      state.lists.forEach(l => {
        const e = l.items[l.activeIndex]; if (!e) return;
        const k = getKey(e.keyId); if (!k) return;
        k.usedRpd += 4; k.usedTokens += 12500;
        if (k.billingType === 'paid') k.spentUsd = Number((k.spentUsd + 0.08).toFixed(2));
        if (getKeyUsagePct(k) >= 100 && l.items.length > 1) { l.activeIndex = (l.activeIndex + 1) % l.items.length; l.failovers++; }
      });
      state.connectedApps.forEach(a => { a.requests += 3; a.tokens += 9500; a.savedUsd = Number((a.savedUsd + 0.14).toFixed(2)); });
      renderAll();
      showToast('تمت محاكاة 10+ طلبات وتحديث الإحصائيات والمراقب العائم');
    }

    function copyText(text) {
      if (navigator.clipboard?.writeText) navigator.clipboard.writeText(text).then(() => showToast('تم النسخ للحافظة')).catch(() => fallbackCopy(text));
      else fallbackCopy(text);
    }
    function fallbackCopy(t) { const ta = document.createElement('textarea'); ta.value = t; document.body.appendChild(ta); ta.select(); try { document.execCommand('copy'); showToast('تم النسخ'); } catch (e) {} ta.remove(); }

    function closeMobileRail() {
      document.getElementById('navRail').classList.remove('open');
      document.getElementById('railBackdrop').classList.remove('open');
    }

    document.addEventListener('click', (e) => {
      const railTab = e.target.closest('.rail-item');
      if (railTab) { state.activeTab = railTab.dataset.tab; state.pendingConfirm = null; closeMobileRail(); if (state.activeTab === 'analytics') refreshLiveAnalyticsFromTauri().then(renderAll); else renderAll(); return; }
      if (e.target.closest('#fwHeader') && !e.target.closest('[data-action]')) { state.floatingCollapsed = !state.floatingCollapsed; renderFloatingWidget(); if (window.lucide) lucide.createIcons(); return; }
      if (e.target.id === 'modalRoot') { closeModal(); return; }
      if (e.target.id === 'railBackdrop') { closeMobileRail(); return; }

      const btn = e.target.closest('[data-action]');
      if (!btn) return;
      const act = btn.dataset.action;

      if (act === 'close-modal') return closeModal();
      if (act === 'go-tab') { state.activeTab = btn.dataset.target; return renderAll(); }
      if (act === 'toggle-hud') { state.floatingCollapsed = !state.floatingCollapsed; return renderAll(); }
      if (act === 'open-list') { state.selectedListId = btn.dataset.listId; state.activeTab = 'lists'; return renderAll(); }
      if (act === 'select-list') { state.selectedListId = btn.dataset.listId; state.pendingConfirm = null; return renderAll(); }
      if (act === 'toggle-list-cap') {
        const l = state.lists.find(x => x.id === btn.dataset.listId);
        const cap = btn.dataset.cap;
        if (l) {
          l.requiredCaps = Array.isArray(l.requiredCaps) ? l.requiredCaps : [];
          if (l.requiredCaps.includes(cap)) l.requiredCaps = l.requiredCaps.filter(x => x !== cap);
          else l.requiredCaps.push(cap);
          syncListToTauri(l).catch(() => {});
          renderLists();
          if (window.lucide) lucide.createIcons();
          showToast(`${CAPABILITIES[cap]?.label || cap}: ${l.requiredCaps.includes(cap) ? 'أصبحت مطلوبة' : 'لم تعد مطلوبة'}`);
        }
        return;
      }
      if (act === 'open-list-modal') return openListModal(btn.dataset.listId || null);
      if (act === 'open-add-step-modal') return openAddStepModal(btn.dataset.listId);
      if (act === 'failover-list') return simulateFailover(btn.dataset.listId);
      if (act === 'duplicate-list') { const s = state.lists.find(l => l.id === btn.dataset.listId); if (s) { const c = JSON.parse(JSON.stringify(s)); c.id = 'list-' + Date.now(); c.name += ' (نسخة)'; c.slug += '-copy'; state.lists.push(c); state.selectedListId = c.id; syncListToTauri(c).catch(() => {}); renderAll(); showToast('تم تكرار القائمة'); } return; }
      if (act === 'ask-delete-list') { state.pendingConfirm = { type: 'delete-list', id: btn.dataset.listId }; return renderAll(); }
      if (act === 'cancel-confirm') { state.pendingConfirm = null; return renderAll(); }
      if (act === 'confirm-delete-list') {
        takeUndoSnapshot();
        const delList = state.lists.find(l => l.id === btn.dataset.listId);
        deleteListInTauri(btn.dataset.listId);
        state.lists = state.lists.filter(l => l.id !== btn.dataset.listId);
        if (delList) state.aliases.filter(a => a.targetSlug === delList.slug).forEach(a => { deleteModelAliasInTauri(a.alias); });
        if (delList) state.aliases = state.aliases.filter(a => a.targetSlug !== delList.slug);
        state.pendingConfirm = null; renderAll(); return showToast('تم حذف القائمة', true);
      }
      if (act === 'open-alias-modal') return openAliasModal();
      if (act === 'change-protocol') return openProtocolModal(btn.dataset.providerId);
      if (act === 'toggle-lang') return toggleLang();
      if (act === 'save-protocol') {
        const pid = btn.dataset.providerId;
        const p = getProvider(pid);
        if (!p) return closeModal();
        p.protocol = document.getElementById('mProtoSel')?.value || 'openai';
        const newUrl = (document.getElementById('mProtoUrl')?.value || '').trim();
        if (newUrl) p.baseUrl = newUrl;
        syncProviderToTauri(p);
        closeModal();
        renderProviders();
        if (window.lucide) lucide.createIcons();
        return showToast(`تم ضبط البروتوكول: ${PROTOCOL_LABELS[p.protocol] || p.protocol}`);
      }
      if (act === 'save-alias') {
        const alias = (document.getElementById('mAliasName')?.value || '').trim();
        const targetSlug = document.getElementById('mAliasTarget')?.value || '';
        if (!alias) return showToast('أدخل اسماً مستعاراً صالحاً', true);
        if (!targetSlug || !state.lists.some(l => l.slug === targetSlug)) return showToast('اختر قائمة هدف صحيحة', true);
        const existing = state.aliases.find(a => a.alias === alias);
        if (existing) existing.targetSlug = targetSlug;
        else state.aliases.push({ alias, targetSlug });
        upsertModelAliasInTauri(alias, targetSlug);
        closeModal();
        renderLists();
        if (window.lucide) lucide.createIcons();
        return showToast(existing ? 'تم تحديث الاسم المستعار' : 'تم إنشاء الاسم المستعار');
      }
      if (act === 'delete-alias') {
        const alias = btn.dataset.alias;
        state.aliases = state.aliases.filter(a => a.alias !== alias);
        deleteModelAliasInTauri(alias);
        renderLists();
        if (window.lucide) lucide.createIcons();
        return showToast('تم حذف الاسم المستعار', true);
      }
      if (act === 'set-active-step') { const l = state.lists.find(x => x.id === btn.dataset.listId); if (l) { l.activeIndex = Number(btn.dataset.idx); renderAll(); } return; }
      if (act === 'move-step') { const l = state.lists.find(x => x.id === btn.dataset.listId); const i = Number(btn.dataset.idx), d = Number(btn.dataset.dir); if (l && i + d >= 0 && i + d < l.items.length) { [l.items[i], l.items[i + d]] = [l.items[i + d], l.items[i]]; if (l.activeIndex === i) l.activeIndex = i + d; else if (l.activeIndex === i + d) l.activeIndex = i; syncListToTauri(l).catch(() => {}); renderAll(); } return; }
      if (act === 'remove-step') { const l = state.lists.find(x => x.id === btn.dataset.listId); if (l) { takeUndoSnapshot(); l.items = l.items.filter(x => x.uid !== btn.dataset.uid); if (l.activeIndex >= l.items.length) l.activeIndex = Math.max(0, l.items.length - 1); syncListToTauri(l).catch(() => {}); renderAll(); showToast('تمت الإزالة', true); } return; }
      if (act === 'toggle-model-cap') { const c = btn.dataset.cap; state.filters.modelCaps = state.filters.modelCaps.includes(c) ? state.filters.modelCaps.filter(x => x !== c) : [...state.filters.modelCaps, c]; renderModels(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'filter-model-billing') { state.filters.modelBilling = btn.dataset.val; renderModels(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'toggle-model-privacy') { state.filters.modelPrivacyOnly = !state.filters.modelPrivacyOnly; renderModels(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'expand-caps') { state.expandedBadges[btn.dataset.uid] = true; renderModels(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'quick-add-to-list') { const t = state.lists.find(l => l.id === state.selectedListId) || state.lists[0]; if (!t) return showToast('أنشئ قائمة أولاً'); t.items.push({ uid: 'qa-' + Date.now(), providerId: btn.dataset.providerId, keyId: btn.dataset.keyId, modelId: btn.dataset.modelId }); syncListToTauri(t).catch(() => {}); renderAll(); return showToast(`تمت الإضافة إلى «${t.name}»`); }
      if (act === 'filter-providers-req') { state.filters.providerReq = btn.dataset.req; state.activeTab = 'providers'; return renderAll(); }
      if (act === 'toggle-prov-details') { const pid = btn.dataset.providerId; state.expandedProviders[pid] = !state.expandedProviders[pid]; renderProviders(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'toggle-expand-all-traps') { state.filters.expandAllTraps = !state.filters.expandAllTraps; renderProviders(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'open-add-key') return openKeyModal(btn.dataset.providerId, null);
      if (act === 'open-add-key-any') return openKeyModal(null, null);
      if (act === 'open-edit-key') return openKeyModal(null, btn.dataset.keyId);
      if (act === 'open-add-provider') return openAddProviderModal(btn.dataset.mode || 'free');
      if (act === 'open-backup-modal') return openBackupModal();
      if (act === 'check-app-updates') return checkAppUpdates();
      if (act === 'open-about-modal') return openAboutDiagnosticsModal();
      if (act === 'open-onboarding') return openOnboardingWizard();
      if (act === 'delete-key') { takeUndoSnapshot(); const kid = btn.dataset.keyId; deleteKeyInTauri(kid); state.keys = state.keys.filter(k => k.id !== kid); state.lists.forEach(l => { l.items = l.items.filter(i => i.keyId !== kid); if (l.activeIndex >= l.items.length) l.activeIndex = Math.max(0, l.items.length - 1); }); renderAll(); return showToast('تم حذف المفتاح', true); }
      if (act === 'ask-delete-provider') { state.pendingConfirm = { type: 'delete-provider', id: btn.dataset.providerId }; return renderAll(); }
      if (act === 'confirm-delete-provider') { takeUndoSnapshot(); const pid = btn.dataset.providerId; deleteProviderInTauri(pid); state.providers = state.providers.filter(p => p.id !== pid); state.keys = state.keys.filter(k => k.providerId !== pid); state.lists.forEach(l => { l.items = l.items.filter(i => i.providerId !== pid); if (l.activeIndex >= l.items.length) l.activeIndex = Math.max(0, l.items.length - 1); }); state.pendingConfirm = null; renderAll(); return showToast('تم حذف المزوّد ومفاتيحه', true); }
      if (act === 'analytics-range') { state.filters.analyticsRange = btn.dataset.val; renderAnalytics(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'analytics-subtab') { state.filters.analyticsSubTab = btn.dataset.val; renderAnalytics(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'analytics-billing') { state.filters.analyticsBilling = btn.dataset.val; renderAnalytics(); if (window.lucide) lucide.createIcons(); return; }
      if (act === 'ledger-refresh') { state.ledger.page = 1; loadLedger(); return; }
      if (act === 'ledger-export') { exportLedgerCsv(); return; }
      if (act === 'ledger-page') {
        const d = parseInt(btn.dataset.val, 10) || 0;
        const maxPage = Math.max(1, Math.ceil(state.ledger.total / state.ledger.pageSize));
        state.ledger.page = Math.max(1, Math.min(state.ledger.page + d, maxPage));
        loadLedger();
        return;
      }
      if (act === 'copy-text') return copyText(btn.dataset.text);
      if (act === 'test-connect') {
        const listName = btn.dataset.listName || '';
        const healthUrl = activeProxyBaseUrl.replace(/\/v1\/?$/, '') + '/health';
        const t0 = performance.now();
        showToast(`جارٍ فحص البروكسي المحلي (${healthUrl})...`, 'info');
        fetch(healthUrl, {
          method: 'GET',
          headers: activeLocalApiKey ? { 'Authorization': 'Bearer ' + activeLocalApiKey } : {}
        })
          .then(async (res) => {
            const ms = Math.round(performance.now() - t0);
            if (res.ok) {
              showToast(`البروكسي المحلي يعمل بنجاح (${res.status} OK · ${ms}ms) لقائمة «${listName}»`, 'success');
            } else {
              showToast(`استجاب البروكسي بحالة غير متوقعة: HTTP ${res.status}`, 'error');
            }
          })
          .catch(() => {
            showToast(
              hasTauriInvoke()
                ? `تعذر الوصول إلى ${healthUrl} — تأكد أن البروكسي المحلي يعمل.`
                : `تعذر الوصول إلى ${healthUrl} (أنت في وضع معاينة المتصفح بدون خادم محلي يعمل على المنفذ ${activeProxyPort}).`,
              'error'
            );
          });
        return;
      }
    });

    document.addEventListener('change', (e) => {
      if (e.target.dataset.action === 'toggle-list-diversity') {
        const l = state.lists.find(x => x.id === e.target.dataset.listId);
        if (l) { l.noConsecutiveProvider = e.target.checked; syncListToTauri(l).catch(() => {}); showToast(l.noConsecutiveProvider ? 'تم تفعيل منع تكرار نفس المزود متتالياً' : 'يمكنك الآن تكرار نفس المزود متتالياً'); }
      }
    });

    document.getElementById('btnToggleTheme').addEventListener('click', () => {
      state.theme = state.theme === 'dark' ? 'light' : 'dark';
      try { localStorage.setItem('ai_router_obsidian_theme', state.theme); } catch (e) {}
      renderAll();
    });
    document.getElementById('btnQuickSim').addEventListener('click', simulateBurst);
    document.getElementById('btnOpenCmd').addEventListener('click', openCommandPalette);
    document.getElementById('btnCloseMobileRail')?.addEventListener('click', closeMobileRail);
    document.getElementById('btnMobileMenu').addEventListener('click', () => {
      document.getElementById('navRail').classList.add('open');
      document.getElementById('railBackdrop').classList.add('open');
    });
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') closeModal();
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openCommandPalette(); }
    });

    // Focus trap (constitution §3): keep Tab navigation inside an open modal.
    document.getElementById('modalRoot').addEventListener('keydown', (e) => {
      if (e.key !== 'Tab') return;
      const panel = document.getElementById('modalPanel');
      const focusables = Array.from(panel.querySelectorAll('button, input, select, textarea, a[href], [tabindex]:not([tabindex="-1"])'))
        .filter(el => !el.disabled && el.offsetParent !== null || el === document.activeElement);
      if (!focusables.length) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (e.shiftKey && (document.activeElement === first || !panel.contains(document.activeElement))) {
        e.preventDefault(); last.focus();
      } else if (!e.shiftKey && (document.activeElement === last || !panel.contains(document.activeElement))) {
        e.preventDefault(); first.focus();
      }
    });

    // Open external provider links in the OS browser. Inside the Tauri webview,
    // target="_blank" navigation is blocked unless routed through the opener plugin.
    document.addEventListener('click', (e) => {
      const anchor = e.target.closest('a[target="_blank"][href]');
      if (!anchor) return;
      const href = anchor.getAttribute('href') || '';
      if (!/^https?:\/\//i.test(href)) return;
      const opener = window.__TAURI__ && window.__TAURI__.opener;
      if (opener && typeof opener.openUrl === 'function') {
        e.preventDefault();
        opener.openUrl(href).catch(err => {
          showToast('تعذر فتح الرابط في المتصفح: ' + err, 'error');
          window.open(href, '_blank', 'noopener,noreferrer');
        });
      }
      // In a normal browser, the default target="_blank" behaviour applies.
    });

    /* Priority+ top-nav overflow: items demote into a "المزيد" dropdown only
       when they actually stop fitting (ResizeObserver), instead of hiding the
       whole nav at an arbitrary breakpoint. Below 900px the mobile menu takes
       over and the nav is hidden anyway. */
    function setupTopNavOverflow() {
      const nav = document.querySelector('.top-nav');
      const header = document.querySelector('.top-header-inner');
      if (!nav || !header || typeof window.ResizeObserver === 'undefined') return;

      const pop = document.createElement('div');
      pop.className = 'nav-overflow-pop';
      const moreBtn = document.createElement('button');
      moreBtn.className = 'rail-item nav-overflow-btn';
      moreBtn.setAttribute('aria-haspopup', 'true');
      moreBtn.style.display = 'none';
      moreBtn.innerHTML = '<span>المزيد</span>';
      header.appendChild(pop);
      nav.appendChild(moreBtn);

      const closePop = () => pop.classList.remove('open');

      function balance() {
        // Hidden nav (mobile) -> restore everything.
        if (nav.offsetWidth === 0) {
          while (pop.firstElementChild) nav.insertBefore(pop.firstElementChild, moreBtn);
          moreBtn.style.display = 'none';
          closePop();
          return;
        }
        // Restore all demoted items, then re-demote from the end until it fits.
        while (pop.firstElementChild) nav.insertBefore(pop.firstElementChild, moreBtn);
        let guard = 0;
        while (nav.scrollWidth > nav.clientWidth && guard++ < 30) {
          const items = [...nav.querySelectorAll('.rail-item:not(.nav-overflow-btn)')];
          if (items.length <= 1) break; // never demote the last visible tab
          pop.appendChild(items[items.length - 1]);
        }
        moreBtn.style.display = pop.firstElementChild ? '' : 'none';
        if (!pop.firstElementChild) closePop();
      }

      moreBtn.addEventListener('click', (e) => {
        e.stopPropagation();
        pop.classList.toggle('open');
      });
      // Tab clicks inside the popover use the global .rail-item delegation;
      // just close the menu afterwards.
      pop.addEventListener('click', () => closePop());
      document.addEventListener('click', (e) => {
        if (!pop.contains(e.target) && !moreBtn.contains(e.target)) closePop();
      });
      document.addEventListener('keydown', (e) => { if (e.key === 'Escape') closePop(); });

      new ResizeObserver(() => balance()).observe(nav);
      window.__navBalance = balance;
      balance();
    }

    // Seamless Desktop Bridge: automatically binds to local Rust/SQLite engine when running inside Tauri v2
    if (hasTauriInvoke()) {      if (window.__TAURI__.event && typeof window.__TAURI__.event.listen === 'function') {
        window.__TAURI__.event.listen('tray-check-updates', () => {
          checkAppUpdates();
        }).catch(() => {});
      }
      window.__TAURI__.core.invoke('get_proxy_info').then((info) => {
        if (info && info.port) {
          activeProxyPort = info.port;
          if (info.base_url) activeProxyBaseUrl = info.base_url;
          if (info.local_api_key) activeLocalApiKey = info.local_api_key;
          renderAll();
          showToast(`يعمل التطبيق محلياً تلقائياً على المنفذ ${info.port} بدون أي إعدادات`);
        }
      }).catch(() => {});
      hydrateFromTauriDb();
    }
    applyLang();
    renderAll();
    setupTopNavOverflow();
