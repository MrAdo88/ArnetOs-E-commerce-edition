// Verbinding met de Rust-kant (Tauri). Buiten Tauri (browser, tests) wordt een
// nep-backend in het geheugen gebruikt, zodat de interface zonder app te bekijken is.

import { invoke } from "@tauri-apps/api/core";
import { formatCents } from "./format";
import type {
  Agent,
  Approval,
  ApprovalStatus,
  BookkeepingMeta,
  ManualEntry,
  Transaction,
  VatCode,
  VatOverview,
  Briefing,
  BackupInfo,
  Concept,
  SubtitleResult,
  SubtitleStatus,
  NewStream,
  ObsStatus,
  PlannedStream,
  StreamMarker,
  StreamOverview,
  DevOverview,
  StudioOverview,
  WebExport,
  LessonsOverview,
  Made,
  MediaOverview,
  RecommendedApp,
  GrowthChannel,
  GrowthAsset,
  GrowthCalendarEntry,
  GrowthPublication,
  YoutubeAccount,
  YoutubePrivacy,
  YoutubeState,
  GrowthMemory,
  GrowthPlatform,
  Lesson,
  PinterestAccount,
  PinterestBoard,
  PinterestState,
  Playbook,
  TiktokAccount,
  TiktokState,
  AdAction,
  MeasureOverview,
  StopLossHit,
  GrowthEconomics,
  GrowthFinding,
  GrowthOverview,
  GrowthPlanItem,
  GrowthProduct,
  GrowthProductInput,
  GrowthRun,
  Experiment,
  ExperimentVariant,
  ExperimentVerdict,
  NewExperiment,
  TrendRadar,
  Podcast,
  NewUtmLink,
  AccountKind,
  LedgerLine,
  LedgerEntry,
  NewJournal,
  AccountTotal,
  ProfitLoss,
  BalanceSheet,
  LedgerCard,
  BankCheck,
  BankTx,
  BankImportReport,
  BankSummary,
  VatReturn,
  VatBox,
  VatLine,
  NewPurchase,
  Purchase,
  PurchaseSuggestion,
  PurchaseSummary,
  Relation,
  RelationInput,
  Quote,
  NewQuote,
  QuoteStatus,
  NewTimeEntry,
  TimeEntry,
  TimerStart,
  RunningTimer,
  HoursSummary,
  InvoiceHoursRequest,
  UtmLink,
  VideoFile,
  VideoResult,
  VideoStatus,
  DropshipOrders,
  OpenOrder,
  ProductCheck,
  PurchaseList,
  Supplier,
  MarketingOverview,
  SeoIssue,
  ChannelResult,
  CheckResult,
  Edition,
  EmergencyStop,
  FinanceOverview,
  FinanceReport,
  Invoice,
  InvoiceLine,
  LogEntry,
  NewInvoice,
  Notification,
  Platform,
  RuntimeInfo,
  SecretName,
  SecretStatus,
  Settings,
  ShopInfo,
  SupportMessage,
  SupportState,
  ShopOrder,
  ShopProduct,
  ShopSummary,
  Task,
} from "./types";

export interface Backend {
  getEdition(): Promise<Edition>;
  /** Aanbevolen apps (Flathub) voor deze editie */
  recommendedApps(): Promise<RecommendedApp[]>;
  /** Opent de app in Ontdekken (alleen apps uit de lijst van de editie) */
  recommendedOpen(id: string): Promise<void>;
  /** Growth Commander (fase 10.1: alleen advies) */
  growthProducts(): Promise<GrowthProduct[]>;
  growthSaveProduct(id: number | null, input: GrowthProductInput): Promise<GrowthProduct>;
  growthDeleteProduct(id: number): Promise<void>;
  growthImportShopify(): Promise<number>;
  growthChannels(): Promise<GrowthChannel[]>;
  growthOverview(id: number): Promise<GrowthOverview>;
  growthAnalyze(id: number): Promise<GrowthRun>;
  growthMakePlan(id: number, start: string, playbook?: string | null): Promise<GrowthPlanItem[]>;
  growthPlanStatus(itemId: number, status: GrowthPlanItem["status"]): Promise<void>;
  growthUpdatePlanItem(itemId: number, hook: string, caption: string, cta: string): Promise<void>;
  growthMakeVideo(itemId: number): Promise<GrowthAsset[]>;
  growthOpenAsset(assetId: number): Promise<void>;
  growthProposeYoutube(assetId: number, title: string, description: string, privacy: YoutubePrivacy): Promise<GrowthPublication>;
  growthCalendar(from: string): Promise<GrowthCalendarEntry[]>;
  growthYoutubeState(): Promise<YoutubeState>;
  growthYoutubeConnect(): Promise<YoutubeAccount>;
  growthYoutubeDisconnect(): Promise<void>;
  growthYoutubeStats(): Promise<number>;
  /** Growth Commander 10.3 */
  growthMeasureOverview(): Promise<MeasureOverview>;
  growthMeasureConnect(): Promise<void>;
  growthMeasureDisconnect(): Promise<void>;
  growthMeasureSync(): Promise<string>;
  growthAdActions(): Promise<AdAction[]>;
  growthStopLossHits(): Promise<StopLossHit[]>;
  growthProposePause(campaignId: string, reason: string): Promise<AdAction>;
  /** Growth Commander 10.4 */
  growthExperiments(productId: number | null): Promise<Experiment[]>;
  growthExperimentCreate(input: NewExperiment): Promise<Experiment>;
  growthExperimentManual(variantId: number, visitors: number | null, conversions: number | null): Promise<Experiment>;
  growthExperimentEvaluate(id: number): Promise<Experiment>;
  growthExperimentStop(id: number): Promise<Experiment>;
  growthTrends(): Promise<TrendRadar>;
  /** Growth Commander 10.5 */
  growthPlaybooks(): Promise<Playbook[]>;
  growthTiktokState(): Promise<TiktokState>;
  growthTiktokConnect(): Promise<TiktokAccount>;
  growthTiktokDisconnect(): Promise<void>;
  growthProposeTiktok(assetId: number, caption: string, privacy: "private" | "public"): Promise<GrowthPublication>;
  growthPinterestState(): Promise<PinterestState>;
  growthPinterestConnect(): Promise<PinterestAccount>;
  growthPinterestDisconnect(): Promise<void>;
  growthPinterestBoards(): Promise<PinterestBoard[]>;
  growthPinterestSetBoard(board: PinterestBoard): Promise<PinterestAccount>;
  growthProposePinterest(assetId: number, title: string, description: string): Promise<GrowthPublication>;
  growthMemory(productId: number | null): Promise<GrowthMemory>;
  growthLessonAdd(productId: number | null, title: string, detail: string): Promise<Lesson>;
  growthLessonDelete(id: number): Promise<void>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<string[]>;
  secretStatus(): Promise<SecretStatus[]>;
  setSecret(name: SecretName, value: string): Promise<void>;
  deleteSecret(name: SecretName): Promise<void>;
  getEmergencyStop(): Promise<EmergencyStop>;
  setEmergencyStop(active: boolean, reason: string): Promise<EmergencyStop>;
  readLog(limit: number): Promise<LogEntry[]>;
  checkOllama(): Promise<CheckResult>;
  testSupabase(): Promise<CheckResult>;
  listAgents(): Promise<Agent[]>;
  setAgentLimits(agentId: string, autoLimitCents: number, hardLimitCents: number | null): Promise<Agent>;
  listPlatforms(): Promise<Platform[]>;
  setPlatformLimit(platform: string, hardLimitCents: number | null): Promise<void>;
  listTasks(limit: number): Promise<Task[]>;
  listApprovals(status: ApprovalStatus | null, limit: number): Promise<Approval[]>;
  decideApproval(id: number, approve: boolean): Promise<Approval>;
  runtimeStatus(): Promise<RuntimeInfo>;
  latestBriefing(): Promise<Briefing | null>;
  clearDemo(): Promise<void>;
  shopifyTest(): Promise<ShopInfo>;
  shopifySyncNow(): Promise<ShopSummary>;
  shopifySummary(): Promise<ShopSummary>;
  shopifyProducts(): Promise<ShopProduct[]>;
  shopifyOrders(limit: number): Promise<ShopOrder[]>;
  listNotifications(limit: number): Promise<Notification[]>;
  sendTestNotification(): Promise<ChannelResult[]>;
  financeOverview(): Promise<FinanceOverview>;
  financeSetCost(productId: string, costCents: number | null): Promise<void>;
  financeLatestReport(): Promise<FinanceReport | null>;
  bookkeepingMeta(): Promise<BookkeepingMeta>;
  bookkeepingOverview(quarter: string): Promise<VatOverview>;
  bookkeepingTransactions(quarter: string): Promise<Transaction[]>;
  bookkeepingAdd(entry: ManualEntry): Promise<void>;
  bookkeepingDelete(id: number): Promise<void>;
  bookkeepingSetCategory(id: number, category: string): Promise<void>;
  bookkeepingExport(quarter: string): Promise<string>;
  /** Btw-aangifte per rubriek; ARNET dient nooit zelf in */
  vatReturn(quarter: string): Promise<VatReturn>;
  vatReturnFiled(quarter: string): Promise<VatReturn>;
  vatReturnUnfile(quarter: string): Promise<void>;
  /** Auditfile (XAF 3.2) van een boekjaar opslaan; geeft het pad */
  auditfileExport(year: number): Promise<string>;
  bookkeepingSuggest(description: string, kind: string): Promise<string>;
  invoicesList(): Promise<Invoice[]>;
  invoiceCreate(invoice: NewInvoice): Promise<Invoice>;
  invoiceDelete(id: number): Promise<void>;
  invoiceMarkPaid(id: number): Promise<void>;
  invoiceRequestSend(id: number): Promise<Approval>;
  invoiceMissingSettings(): Promise<string[]>;
  invoicePreview(id: number): Promise<string>;
  smtpTest(): Promise<string>;
  supportList(): Promise<SupportMessage[]>;
  supportStatus(): Promise<SupportState>;
  supportCheckNow(): Promise<number>;
  supportSaveDraft(id: number, text: string): Promise<void>;
  supportIgnore(id: number): Promise<void>;
  supportRequestReply(id: number, text: string): Promise<Approval>;
  marketingOverview(): Promise<MarketingOverview>;
  marketingSeo(): Promise<SeoIssue[]>;
  marketingSyncNow(): Promise<MarketingOverview>;
  marketingConcept(productId: string, kind: "social" | "email"): Promise<Concept>;
  dropshipProducts(): Promise<ProductCheck[]>;
  dropshipOrders(): Promise<DropshipOrders>;
  dropshipSetSupplier(productId: string, supplier: Supplier | null): Promise<void>;
  dropshipMarkOrdered(orderId: string, ordered: boolean, note: string): Promise<void>;
  videoStatus(): Promise<VideoStatus>;
  videoList(): Promise<VideoFile[]>;
  videoPickFile(): Promise<string | null>;
  videoProduct(productId: string): Promise<VideoResult>;
  videoRemoveSilences(path: string): Promise<VideoResult>;
  videoShorts(path: string): Promise<VideoResult[]>;
  videoOpen(path: string | null): Promise<void>;
  openLink(url: string): Promise<void>;
  backupCreate(password: string): Promise<BackupInfo | null>;
  backupRestore(password: string): Promise<string | null>;
  streamOverview(): Promise<StreamOverview>;
  subtitlesStatus(): Promise<SubtitleStatus>;
  subtitlesDownload(model: string): Promise<void>;
  subtitlesMake(path: string, burn: boolean): Promise<SubtitleResult>;
  streamPlan(stream: NewStream): Promise<PlannedStream>;
  streamSetCheck(id: number, index: number, done: boolean): Promise<void>;
  streamDelete(id: number): Promise<void>;
  streamConcept(id: number): Promise<[string, string]>;
  streamObsCheck(): Promise<ObsStatus>;
  /** OBS-WebSocket aanzetten en koppelen; geeft een melding terug. */
  streamObsAutoconnect(): Promise<string>;
  streamMark(label: string): Promise<StreamMarker>;
  streamMakeClips(session: string, path: string | null): Promise<VideoResult[]>;
  /** Developer Edition: tools, projecten en databases */
  devOverview(): Promise<DevOverview>;
  /** Een project uit ~/Projecten openen in VSCodium */
  devOpenProject(path: string): Promise<void>;
  /** Design Edition */
  studioOverview(): Promise<StudioOverview>;
  studioOpenFile(path: string): Promise<void>;
  studioWebExport(path: string, maxPx: number): Promise<WebExport>;
  /** Education Edition */
  lessonsOverview(): Promise<LessonsOverview>;
  lessonsOpenFile(path: string): Promise<void>;
  lessonsHandout(path: string): Promise<Made>;
  lessonsQr(url: string): Promise<Made>;
  /** Media Edition */
  mediaOverview(): Promise<MediaOverview>;
  mediaOpenFile(path: string): Promise<void>;
  mediaPodcast(path: string): Promise<Podcast>;
  /** Campagnelink met UTM-codes maken en bewaren */
  utmCreate(link: NewUtmLink): Promise<UtmLink>;
  utmRecent(): Promise<UtmLink[]>;
  utmDelete(id: number): Promise<void>;
  /** Urenregistratie */
  hoursList(fromDay: string): Promise<TimeEntry[]>;
  hoursAdd(entry: NewTimeEntry): Promise<TimeEntry>;
  hoursDelete(id: number): Promise<void>;
  hoursSummary(): Promise<HoursSummary>;
  hoursTimerStart(timer: TimerStart): Promise<RunningTimer>;
  hoursTimerStop(): Promise<TimeEntry>;
  hoursTimerCancel(): Promise<void>;
  /** Conceptfactuur van de open uren van een klant */
  hoursInvoice(request: InvoiceHoursRequest): Promise<Invoice>;
  /** Bankafschrift (base64) inlezen */
  bankImport(data: string): Promise<BankImportReport>;
  bankList(all: boolean): Promise<BankTx[]>;
  bankSummary(): Promise<BankSummary>;
  bankSuggestions(id: number): Promise<Invoice[]>;
  bankLink(id: number, invoiceId: number): Promise<void>;
  bankUnlink(id: number): Promise<void>;
  bankBook(id: number, vatCode: string, category: string, description: string): Promise<void>;
  bankBookAccount(id: number, account: string, description: string): Promise<void>;
  bankPurchaseSuggestions(id: number): Promise<Purchase[]>;
  bankLinkPurchase(id: number, purchaseId: number): Promise<void>;
  /** Inkoopfacturen en crediteuren */
  purchasesList(openOnly: boolean): Promise<Purchase[]>;
  purchasesSummary(): Promise<PurchaseSummary>;
  purchaseCreate(purchase: NewPurchase): Promise<Purchase>;
  purchaseDelete(id: number): Promise<void>;
  purchasePaid(id: number, day: string): Promise<void>;
  purchaseUnpaid(id: number): Promise<void>;
  /** PDF (base64) lezen → voorstel */
  purchaseReadPdf(data: string): Promise<PurchaseSuggestion>;
  purchaseOpenAttachment(id: number): Promise<void>;
  /** Grootboek */
  ledgerAccounts(): Promise<[string, string, AccountKind][]>;
  ledgerProfitLoss(from: string, until: string): Promise<ProfitLoss>;
  ledgerBalance(at: string): Promise<BalanceSheet>;
  ledgerCard(account: string, from: string, until: string): Promise<LedgerCard>;
  ledgerJournals(): Promise<LedgerEntry[]>;
  ledgerAddJournal(journal: NewJournal, opening: boolean): Promise<number>;
  ledgerDeleteJournal(id: number): Promise<void>;
  ledgerBankCheck(): Promise<BankCheck>;
  /** Relaties (klanten en leveranciers) */
  relationsList(includeArchived: boolean): Promise<Relation[]>;
  relationCreate(relation: RelationInput): Promise<Relation>;
  relationUpdate(id: number, relation: RelationInput): Promise<Relation>;
  relationArchive(id: number, archived: boolean): Promise<void>;
  /** Klanten van bestaande facturen overnemen; geeft het aantal nieuwe */
  relationsImport(): Promise<number>;
  /** Offertes */
  quotesList(): Promise<Quote[]>;
  quoteCreate(quote: NewQuote): Promise<Quote>;
  quoteUpdate(id: number, quote: NewQuote): Promise<Quote>;
  quoteDelete(id: number): Promise<void>;
  quoteStatus(id: number, status: QuoteStatus): Promise<Quote>;
  /** Geaccepteerde offerte → conceptfactuur */
  quoteInvoice(id: number): Promise<Invoice>;
  /** PDF opslaan; geeft het pad */
  quotePdf(id: number): Promise<string>;
}

export const tauriBackend: Backend = {
  getEdition: () => invoke("get_edition"),
  recommendedApps: () => invoke("recommended_apps"),
  recommendedOpen: (id) => invoke("recommended_open", { id }),
  growthProducts: () => invoke("growth_products"),
  growthSaveProduct: (id, input) => invoke("growth_save_product", { id, input }),
  growthDeleteProduct: (id) => invoke("growth_delete_product", { id }),
  growthImportShopify: () => invoke("growth_import_shopify"),
  growthChannels: () => invoke("growth_channels"),
  growthOverview: (id) => invoke("growth_overview", { id }),
  growthAnalyze: (id) => invoke("growth_analyze", { id }),
  growthMakePlan: (id, start, playbook) => invoke("growth_make_plan", { id, start, playbook: playbook ?? null }),
  growthPlanStatus: (itemId, status) => invoke("growth_plan_status", { itemId, status }),
  growthUpdatePlanItem: (itemId, hook, caption, cta) => invoke("growth_update_plan_item", { itemId, hook, caption, cta }),
  growthMakeVideo: (itemId) => invoke("growth_make_video", { itemId }),
  growthOpenAsset: (assetId) => invoke("growth_open_asset", { assetId }),
  growthProposeYoutube: (assetId, title, description, privacy) => invoke("growth_propose_youtube", { assetId, title, description, privacy }),
  growthCalendar: (from) => invoke("growth_calendar", { from }),
  growthYoutubeState: () => invoke("growth_youtube_state"),
  growthYoutubeConnect: () => invoke("growth_youtube_connect"),
  growthYoutubeDisconnect: () => invoke("growth_youtube_disconnect"),
  growthYoutubeStats: () => invoke("growth_youtube_stats"),
  growthMeasureOverview: () => invoke("growth_measure_overview"),
  growthMeasureConnect: () => invoke("growth_measure_connect"),
  growthMeasureDisconnect: () => invoke("growth_measure_disconnect"),
  growthMeasureSync: () => invoke("growth_measure_sync"),
  growthAdActions: () => invoke("growth_ad_actions"),
  growthStopLossHits: () => invoke("growth_stop_loss_hits"),
  growthProposePause: (campaignId, reason) => invoke("growth_propose_pause", { campaignId, reason }),
  growthExperiments: (productId) => invoke("growth_experiments", { productId }),
  growthExperimentCreate: (input) => invoke("growth_experiment_create", { input }),
  growthExperimentManual: (variantId, visitors, conversions) => invoke("growth_experiment_manual", { variantId, visitors, conversions }),
  growthExperimentEvaluate: (id) => invoke("growth_experiment_evaluate", { id }),
  growthExperimentStop: (id) => invoke("growth_experiment_stop", { id }),
  growthTrends: () => invoke("growth_trends"),
  growthPlaybooks: () => invoke("growth_playbooks"),
  growthTiktokState: () => invoke("growth_tiktok_state"),
  growthTiktokConnect: () => invoke("growth_tiktok_connect"),
  growthTiktokDisconnect: () => invoke("growth_tiktok_disconnect"),
  growthProposeTiktok: (assetId, caption, privacy) => invoke("growth_propose_tiktok", { assetId, caption, privacy }),
  growthPinterestState: () => invoke("growth_pinterest_state"),
  growthPinterestConnect: () => invoke("growth_pinterest_connect"),
  growthPinterestDisconnect: () => invoke("growth_pinterest_disconnect"),
  growthPinterestBoards: () => invoke("growth_pinterest_boards"),
  growthPinterestSetBoard: (board) => invoke("growth_pinterest_set_board", { board }),
  growthProposePinterest: (assetId, title, description) => invoke("growth_propose_pinterest", { assetId, title, description }),
  growthMemory: (productId) => invoke("growth_memory", { productId }),
  growthLessonAdd: (productId, title, detail) => invoke("growth_lesson_add", { productId, title, detail }),
  growthLessonDelete: (id) => invoke("growth_lesson_delete", { id }),
  getSettings: () => invoke("get_settings"),
  saveSettings: (settings) => invoke("save_settings", { settings }),
  secretStatus: () => invoke("secret_status"),
  setSecret: (name, value) => invoke("set_secret", { name, value }),
  deleteSecret: (name) => invoke("delete_secret", { name }),
  getEmergencyStop: () => invoke("get_emergency_stop"),
  setEmergencyStop: (active, reason) => invoke("set_emergency_stop", { active, reason }),
  readLog: (limit) => invoke("read_log", { limit }),
  checkOllama: () => invoke("check_ollama"),
  testSupabase: () => invoke("test_supabase"),
  listAgents: () => invoke("list_agents"),
  setAgentLimits: (agentId, autoLimitCents, hardLimitCents) =>
    invoke("set_agent_limits", { agentId, autoLimitCents, hardLimitCents }),
  listPlatforms: () => invoke("list_platforms"),
  setPlatformLimit: (platform, hardLimitCents) => invoke("set_platform_limit", { platform, hardLimitCents }),
  listTasks: (limit) => invoke("list_tasks", { limit }),
  listApprovals: (status, limit) => invoke("list_approvals", { status, limit }),
  decideApproval: (id, approve) => invoke("decide_approval", { id, approve }),
  runtimeStatus: () => invoke("runtime_status"),
  latestBriefing: () => invoke("latest_briefing"),
  clearDemo: () => invoke("clear_demo"),
  shopifyTest: () => invoke("shopify_test"),
  shopifySyncNow: () => invoke("shopify_sync_now"),
  shopifySummary: () => invoke("shopify_summary"),
  shopifyProducts: () => invoke("shopify_products"),
  shopifyOrders: (limit) => invoke("shopify_orders", { limit }),
  listNotifications: (limit) => invoke("list_notifications", { limit }),
  sendTestNotification: () => invoke("send_test_notification"),
  financeOverview: () => invoke("finance_overview"),
  financeSetCost: (productId, costCents) => invoke("finance_set_cost", { productId, costCents }),
  financeLatestReport: () => invoke("finance_latest_report"),
  bookkeepingMeta: () => invoke("bookkeeping_meta"),
  bookkeepingOverview: (quarter) => invoke("bookkeeping_overview", { quarter }),
  bookkeepingTransactions: (quarter) => invoke("bookkeeping_transactions", { quarter }),
  bookkeepingAdd: (entry) => invoke("bookkeeping_add", { entry }),
  bookkeepingDelete: (id) => invoke("bookkeeping_delete", { id }),
  bookkeepingSetCategory: (id, category) => invoke("bookkeeping_set_category", { id, category }),
  bookkeepingExport: (quarter) => invoke("bookkeeping_export", { quarter }),
  vatReturn: (quarter) => invoke("vat_return", { quarter }),
  vatReturnFiled: (quarter) => invoke("vat_return_filed", { quarter }),
  vatReturnUnfile: (quarter) => invoke("vat_return_unfile", { quarter }),
  auditfileExport: (year) => invoke("auditfile_export", { year }),
  bookkeepingSuggest: (description, kind) => invoke("bookkeeping_suggest", { description, kind }),
  invoicesList: () => invoke("invoices_list"),
  invoiceCreate: (invoice) => invoke("invoice_create", { invoice }),
  invoiceDelete: (id) => invoke("invoice_delete", { id }),
  invoiceMarkPaid: (id) => invoke("invoice_mark_paid", { id }),
  invoiceRequestSend: (id) => invoke("invoice_request_send", { id }),
  invoiceMissingSettings: () => invoke("invoice_missing_settings"),
  invoicePreview: (id) => invoke("invoice_preview", { id }),
  smtpTest: () => invoke("smtp_test"),
  supportList: () => invoke("support_list"),
  supportStatus: () => invoke("support_status"),
  supportCheckNow: () => invoke("support_check_now"),
  supportSaveDraft: (id, text) => invoke("support_save_draft", { id, text }),
  supportIgnore: (id) => invoke("support_ignore", { id }),
  supportRequestReply: (id, text) => invoke("support_request_reply", { id, text }),
  marketingOverview: () => invoke("marketing_overview"),
  marketingSeo: () => invoke("marketing_seo"),
  marketingSyncNow: () => invoke("marketing_sync_now"),
  marketingConcept: (productId, kind) => invoke("marketing_concept", { productId, kind }),
  dropshipProducts: () => invoke("dropship_products"),
  dropshipOrders: () => invoke("dropship_orders"),
  dropshipSetSupplier: (productId, supplier) => invoke("dropship_set_supplier", { productId, supplier }),
  dropshipMarkOrdered: (orderId, ordered, note) => invoke("dropship_mark_ordered", { orderId, ordered, note }),
  videoStatus: () => invoke("video_status"),
  videoList: () => invoke("video_list"),
  videoPickFile: () => invoke("video_pick_file"),
  videoProduct: (productId) => invoke("video_product", { productId }),
  videoRemoveSilences: (path) => invoke("video_remove_silences", { path }),
  videoShorts: (path) => invoke("video_shorts", { path }),
  videoOpen: (path) => invoke("video_open", { path }),
  openLink: (url) => invoke("open_link", { url }),
  backupCreate: (password) => invoke("backup_create", { password }),
  backupRestore: (password) => invoke("backup_restore", { password }),
  streamOverview: () => invoke("stream_overview"),
  devOverview: () => invoke("dev_overview"),
  devOpenProject: (path) => invoke("dev_open_project", { path }),
  studioOverview: () => invoke("studio_overview"),
  studioOpenFile: (path) => invoke("studio_open_file", { path }),
  studioWebExport: (path, maxPx) => invoke("studio_web_export", { path, maxPx }),
  lessonsOverview: () => invoke("lessons_overview"),
  lessonsOpenFile: (path) => invoke("lessons_open_file", { path }),
  lessonsHandout: (path) => invoke("lessons_handout", { path }),
  lessonsQr: (url) => invoke("lessons_qr", { url }),
  mediaOverview: () => invoke("media_overview"),
  mediaOpenFile: (path) => invoke("media_open_file", { path }),
  mediaPodcast: (path) => invoke("media_podcast", { path }),
  utmCreate: (link) => invoke("utm_create", { link }),
  utmRecent: () => invoke("utm_recent"),
  utmDelete: (id) => invoke("utm_delete", { id }),
  hoursList: (fromDay) => invoke("hours_list", { fromDay }),
  hoursAdd: (entry) => invoke("hours_add", { entry }),
  hoursDelete: (id) => invoke("hours_delete", { id }),
  hoursSummary: () => invoke("hours_summary"),
  hoursTimerStart: (timer) => invoke("hours_timer_start", { timer }),
  hoursTimerStop: () => invoke("hours_timer_stop"),
  hoursTimerCancel: () => invoke("hours_timer_cancel"),
  hoursInvoice: (request) => invoke("hours_invoice", { request }),
  bankImport: (data) => invoke("bank_import", { data }),
  bankList: (all) => invoke("bank_list", { all }),
  bankSummary: () => invoke("bank_summary"),
  bankSuggestions: (id) => invoke("bank_suggestions", { id }),
  bankLink: (id, invoiceId) => invoke("bank_link", { id, invoiceId }),
  bankUnlink: (id) => invoke("bank_unlink", { id }),
  bankBook: (id, vatCode, category, description) => invoke("bank_book", { id, vatCode, category, description }),
  bankBookAccount: (id, account, description) => invoke("bank_book_account", { id, account, description }),
  bankPurchaseSuggestions: (id) => invoke("bank_purchase_suggestions", { id }),
  bankLinkPurchase: (id, purchaseId) => invoke("bank_link_purchase", { id, purchaseId }),
  purchasesList: (openOnly) => invoke("purchases_list", { openOnly }),
  purchasesSummary: () => invoke("purchases_summary"),
  purchaseCreate: (purchase) => invoke("purchase_create", { purchase }),
  purchaseDelete: (id) => invoke("purchase_delete", { id }),
  purchasePaid: (id, day) => invoke("purchase_paid", { id, day }),
  purchaseUnpaid: (id) => invoke("purchase_unpaid", { id }),
  purchaseReadPdf: (data) => invoke("purchase_read_pdf", { data }),
  purchaseOpenAttachment: (id) => invoke("purchase_open_attachment", { id }),
  ledgerAccounts: () => invoke("ledger_accounts"),
  ledgerProfitLoss: (from, until) => invoke("ledger_profit_loss", { from, until }),
  ledgerBalance: (at) => invoke("ledger_balance", { at }),
  ledgerCard: (account, from, until) => invoke("ledger_card", { account, from, until }),
  ledgerJournals: () => invoke("ledger_journals"),
  ledgerAddJournal: (journal, opening) => invoke("ledger_add_journal", { journal, opening }),
  ledgerDeleteJournal: (id) => invoke("ledger_delete_journal", { id }),
  ledgerBankCheck: () => invoke("ledger_bank_check"),
  relationsList: (includeArchived) => invoke("relations_list", { includeArchived }),
  relationCreate: (relation) => invoke("relation_create", { relation }),
  relationUpdate: (id, relation) => invoke("relation_update", { id, relation }),
  relationArchive: (id, archived) => invoke("relation_archive", { id, archived }),
  relationsImport: () => invoke("relations_import"),
  quotesList: () => invoke("quotes_list"),
  quoteCreate: (quote) => invoke("quote_create", { quote }),
  quoteUpdate: (id, quote) => invoke("quote_update", { id, quote }),
  quoteDelete: (id) => invoke("quote_delete", { id }),
  quoteStatus: (id, status) => invoke("quote_status", { id, status }),
  quoteInvoice: (id) => invoke("quote_invoice", { id }),
  quotePdf: (id) => invoke("quote_pdf", { id }),
  subtitlesStatus: () => invoke("subtitles_status"),
  subtitlesDownload: (model) => invoke("subtitles_download", { model }),
  subtitlesMake: (path, burn) => invoke("subtitles_make", { path, burn }),
  streamPlan: (stream) => invoke("stream_plan", { stream }),
  streamSetCheck: (id, index, done) => invoke("stream_set_check", { id, index, done }),
  streamDelete: (id) => invoke("stream_delete", { id }),
  streamConcept: (id) => invoke("stream_concept", { id }),
  streamObsCheck: () => invoke("stream_obs_check"),
  streamObsAutoconnect: () => invoke("stream_obs_autoconnect"),
  streamMark: (label) => invoke("stream_mark", { label }),
  streamMakeClips: (session, path) => invoke("stream_make_clips", { session, path }),
};

/** Totalen van een factuur, zoals facturatie.rs ze berekent. */
export function invoiceTotals(lines: InvoiceLine[]) {
  const rate = { hoog: 21, laag: 9, nul: 0, verlegd: 0, geen: 0 } as const;
  const vat: [string, number, number][] = [];
  (["hoog", "laag", "nul", "verlegd", "geen"] as const).forEach((code) => {
    const ls = lines.filter((l) => l.vat_code === code);
    if (!ls.length) return;
    const base = ls.reduce((s, l) => s + l.quantity * l.unit_cents, 0);
    vat.push([code, base, Math.round((base * rate[code]) / 100)]);
  });
  const net = lines.reduce((s, l) => s + l.quantity * l.unit_cents, 0);
  return { net_cents: net, vat, total_cents: net + vat.reduce((s, v) => s + v[2], 0) };
}

/** Landcodes van btw-nummers in de andere EU-landen (zoals relaties::EU_VAT_PREFIXES). */
const EU_VAT_PREFIXES = ["AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "EL", "ES", "FI", "FR", "HR", "HU", "IE", "IT", "LT", "LU", "LV", "MT", "PL", "PT", "RO", "SE", "SI", "SK", "XI"];

/** Zelfde controle als facturatie::check_reverse_charge; geeft het genormaliseerde btw-nummer. */
export function checkReverseCharge(lines: InvoiceLine[], vatId: string): string {
  const v = vatId.replace(/[\s.]/g, "").toUpperCase();
  if (v && !/^[A-Z]{2}[A-Z0-9]{2,13}$/.test(v)) throw "Ongeldig btw-nummer van de klant (bijv. DE123456789)";
  const reverse = lines.filter((l) => l.vat_code === "verlegd").length;
  if (reverse) {
    if (reverse !== lines.length) throw "Bij verlegde btw moeten alle regels 'btw verlegd' zijn; maak voor de rest een aparte factuur";
    if (!v) throw "Bij verlegde btw is het btw-nummer van de klant verplicht";
    if (!EU_VAT_PREFIXES.includes(v.slice(0, 2))) throw "Btw verleggen kan alleen naar een ondernemer in een ander EU-land (btw-nummer zoals DE…, BE…, FR…)";
  }
  return v;
}

/** Kwartaal van een datum, bijv. "2026-Q4" (zelfde als de Rust-kant). */
export function quarterOf(day: string): string {
  const [y, m] = day.split("-").map(Number);
  return `${y}-Q${Math.floor((m - 1) / 3) + 1}`;
}

const CATEGORIES = [
  "Omzet webshop",
  "Overige inkomsten",
  "Inkoop",
  "Advertenties",
  "Verzendkosten",
  "Software & abonnementen",
  "Bank- en betaalkosten",
  "Overige kosten",
];

/** Kostencategorieën op een inkoopfactuur (zoals inkoop::COST_CATEGORIES). */
export const COST_CATEGORIES = CATEGORIES.slice(2);

/** Btw over een nettobedrag, zoals inkoop::vat_on. */
export function vatOn(net: number, code: VatCode): number {
  const pct = code === "hoog" || code === "verlegd" || code === "verlegd_buiten_eu" ? 21 : code === "laag" ? 9 : 0;
  return Math.floor((net * pct + 50) / 100);
}

/** Btw naar jou verlegd (EU of buiten de EU): bedrag zonder btw, zoals boekhouding::is_reverse_charge. */
export const isReverseCharge = (code: string) => code === "verlegd" || code === "verlegd_buiten_eu";

/** Btw bij een bedrag, zoals in boekhouding.rs. */
function vatFor(gross: number, code: VatCode): number {
  if (code === "hoog") return Math.round((gross * 21) / 121);
  if (code === "laag") return Math.round((gross * 9) / 109);
  if (code === "verlegd" || code === "verlegd_buiten_eu") return Math.round((gross * 21) / 100);
  return 0;
}

const SECRET_LABELS: Record<SecretName, string> = {
  openai_api_key: "OpenAI API-sleutel",
  anthropic_api_key: "Claude (Anthropic) API-sleutel",
  supabase_anon_key: "Supabase anon-sleutel",
  shopify_client_secret: "Shopify Client-secret",
  shopify_access_token: "Shopify Admin API-sleutel (oude custom app)",
  callmebot_api_key: "CallMeBot API-sleutel (WhatsApp)",
  smtp_password: "Wachtwoord e-mail",
  obs_password: "OBS WebSocket-wachtwoord",
  meta_access_token: "Meta-toegangssleutel (alleen lezen)",
  youtube_client_secret: "YouTube client-secret (Google Cloud)",
  youtube_refresh_token: "YouTube-toegang (vernieuwingssleutel)",
  google_measure_refresh_token: "Google Analytics en Search Console (alleen lezen)",
  meta_manage_token: "Meta-sleutel om campagnes te pauzeren (ads_management)",
  tiktok_client_secret: "TikTok client secret (TikTok-app)",
  tiktok_refresh_token: "TikTok-toegang (vernieuwingssleutel)",
  pinterest_app_secret: "Pinterest app secret (Pinterest-app)",
  pinterest_refresh_token: "Pinterest-toegang (vernieuwingssleutel)",
};

const kpi = () => ({ done: 0, failed: 0, rejected: 0, open: 0, failure_rate: 0, spent_today_cents: 0 });

/** Nep-backend met dezelfde regels als de Rust-kant (validatie, logboek). */
const ALL_PAGES = ["dashboard", "growth", "agents", "tasks", "approvals", "webshop", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "support", "marketing", "dropshipping", "video", "stream", "notifications", "log", "settings"];
const ALL_AGENTS = ["ceo", "growth", "shopify", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "dropshipping", "klantenservice", "stream"];

/** Zelfde profielen als crates/arnet-core/src/edition.rs (voor de demo in de browser en de tests). */
export function mockEdition(id = "e-commerce"): Edition {
  if (id === "media") {
    return {
      id,
      name: "Media Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "education") {
    return {
      id,
      name: "Education Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "support", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "klantenservice"],
    };
  }
  if (id === "design") {
    return {
      id,
      name: "Design Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "business") {
    return {
      id,
      name: "Business Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "support", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "finance", "boekhouding", "facturatie", "klantenservice"],
    };
  }
  if (id === "marketing") {
    return {
      id,
      name: "Marketing Edition",
      version: "1.0",
      pages: ["dashboard", "growth", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "notifications", "log", "settings"],
      agents: ["ceo", "growth", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "developer") {
    return {
      id,
      name: "Developer Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "marketing", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "marketing", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "creators") {
    return {
      id,
      name: "Creators Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"],
    };
  }
  return { id, name: "E-commerce Edition", version: "1.0", pages: ALL_PAGES, agents: ALL_AGENTS };
}

/** Rekeningschema, zelfde als grootboek::ACCOUNTS. */
export const GL_ACCOUNTS: [string, string, AccountKind][] = [
  ["0200", "Inventaris", "activa"],
  ["0210", "Vervoermiddelen", "activa"],
  ["1000", "Kas", "activa"],
  ["1100", "Bank", "activa"],
  ["1300", "Debiteuren", "activa"],
  ["1350", "Te ontvangen van Shopify", "activa"],
  ["1510", "Voorbelasting (te vorderen btw)", "activa"],
  ["3000", "Voorraad", "activa"],
  ["0500", "Eigen vermogen", "passiva"],
  ["0510", "Privé (opnamen en stortingen)", "passiva"],
  ["0700", "Lening", "passiva"],
  ["1500", "Te betalen btw", "passiva"],
  ["1520", "Btw verlegd", "passiva"],
  ["1530", "Btw buitenland (OSS)", "passiva"],
  ["1540", "Af te dragen btw (aangifte)", "passiva"],
  ["1600", "Crediteuren", "passiva"],
  ["1700", "Nog te betalen kosten", "passiva"],
  ["4000", "Personeelskosten", "kosten"],
  ["4100", "Huisvestingskosten", "kosten"],
  ["4200", "Vervoerskosten", "kosten"],
  ["4300", "Kantoorkosten", "kosten"],
  ["4500", "Software en abonnementen", "kosten"],
  ["4600", "Advertentiekosten", "kosten"],
  ["4700", "Verzendkosten", "kosten"],
  ["4800", "Afschrijvingen", "kosten"],
  ["4900", "Bank- en betaalkosten", "kosten"],
  ["4990", "Overige kosten", "kosten"],
  ["7000", "Inkoopwaarde van de omzet", "kosten"],
  ["8000", "Omzet webshop", "opbrengst"],
  ["8010", "Omzet facturen", "opbrengst"],
  ["8900", "Overige opbrengsten", "opbrengst"],
  ["9000", "Rente en financiële baten en lasten", "kosten"],
];
const CATEGORY_ACCOUNT: Record<string, string> = {
  "Omzet webshop": "8000",
  "Omzet facturen": "8010",
  "Overige inkomsten": "8900",
  Inkoop: "7000",
  Advertenties: "4600",
  Verzendkosten: "4700",
  "Software & abonnementen": "4500",
  "Bank- en betaalkosten": "4900",
};

/** Zelfde als grootboek::from_cashbook. */
export function cashbookLines(kind: string, category: string, gross: number, vat: number, code: string, source: string): LedgerLine[] {
  const counter = source === "factuur" ? "1300" : source === "inkoop" ? "1600" : source === "shopify" ? "1350" : "1100";
  const main = CATEGORY_ACCOUNT[category] ?? "4990";
  const dr = (account: string, c: number) => ({ account, debit_cents: c, credit_cents: 0 });
  const cr = (account: string, c: number) => ({ account, debit_cents: 0, credit_cents: c });
  if (kind === "inkomst") return [dr(counter, gross), cr(main, gross - vat), ...(vat ? [cr(code === "hoog" || code === "laag" ? "1500" : "1530", vat)] : [])];
  if (isReverseCharge(code)) return [dr(main, gross), cr(counter, gross), ...(vat ? [dr("1510", vat), cr("1520", vat)] : [])];
  return [dr(main, gross - vat), ...(vat ? [dr("1510", vat)] : []), cr(counter, gross)];
}

/** Zelfde als uren::parse_minutes: "2:30", "2,5", "2u", "90m", "45" → minuten. */
export function parseDuration(input: string): number {
  const s = input.trim().toLowerCase().replace(/\s/g, "");
  const bad = `'${input}' is geen tijdsduur. Schrijf bijv. 2:30, 2,5 of 90m`;
  let minutes: number;
  if (s.includes(":")) {
    const [h, m] = s.split(":");
    if (!/^\d+$/.test(h) || !/^\d+$/.test(m) || Number(m) >= 60) throw bad;
    minutes = Number(h) * 60 + Number(m);
  } else if (s.endsWith("m")) {
    if (!/^\d+$/.test(s.slice(0, -1))) throw bad;
    minutes = Number(s.slice(0, -1));
  } else if (/[,.]/.test(s) || /[uh]$/.test(s)) {
    const h = Number(s.replace(/[uh]$/, "").replace(",", "."));
    if (!Number.isFinite(h) || s.replace(/[uh]$/, "") === "") throw bad;
    minutes = Math.round(h * 60);
  } else {
    if (!/^\d+$/.test(s)) throw bad;
    minutes = Number(s);
  }
  if (minutes < 1 || minutes > 24 * 60) throw "Een registratie is minimaal 1 minuut en maximaal 24 uur";
  return minutes;
}

/** 150 → "2:30" */
export const formatMinutes = (m: number) => `${Math.floor(m / 60)}:${String(m % 60).padStart(2, "0")}`;

/** Zelfde afronding als uren::amount */
export const hoursAmount = (minutes: number, rateCents: number) => Math.floor((minutes * rateCents + 30) / 60);

/** Maandag van de week van een datum, als JJJJ-MM-DD (lokale tijd). */
export function mondayOf(d: Date): string {
  const m = new Date(d.getFullYear(), d.getMonth(), d.getDate() - ((d.getDay() + 6) % 7));
  return `${m.getFullYear()}-${String(m.getMonth() + 1).padStart(2, "0")}-${String(m.getDate()).padStart(2, "0")}`;
}

/** Zelfde regels als utm.rs: kleine letters, spaties → streepjes. */
export function utmValue(v: string): string {
  return v.trim().toLowerCase().split(/\s+/).filter(Boolean).join("-");
}

/** Zelfde als utm::build in Rust (voor de demo in de browser en de tests). */
export function buildUtm(link: NewUtmLink): string {
  const base = link.base.trim();
  if (!/^https?:\/\//i.test(base)) throw "De link moet beginnen met https:// (of http://)";
  const host = base.split("://")[1]?.split(/[/?#]/)[0] ?? "";
  if (!host.includes(".")) throw "Dat is geen volledige link (er ontbreekt een websitenaam zoals jouwwinkel.nl)";
  if (/\s/.test(base)) throw "Er staan spaties in de link";
  for (const [name, v] of [["bron (source)", link.source], ["medium", link.medium], ["campagne", link.campaign]] as const) {
    if (!utmValue(v)) throw `Vul de ${name} in`;
  }
  const [withoutFragment, ...frag] = base.split("#");
  const [path, query = ""] = withoutFragment.split("?");
  const params = query.split("&").filter((p) => p && !p.toLowerCase().startsWith("utm_"));
  const enc = (v: string) => Array.from(new TextEncoder().encode(v), (b) => (/[A-Za-z0-9\-._~]/.test(String.fromCharCode(b)) ? String.fromCharCode(b) : "%" + b.toString(16).toUpperCase().padStart(2, "0"))).join("");
  const codes: [string, string][] = [["utm_source", link.source], ["utm_medium", link.medium], ["utm_campaign", link.campaign], ["utm_term", link.term], ["utm_content", link.content]];
  for (const [k, v] of codes) {
    const c = utmValue(v);
    if (c) params.push(`${k}=${enc(c)}`);
  }
  return `${path}?${params.join("&")}${frag.length ? "#" + frag.join("#") : ""}`;
}

/** Voorbeeldgegevens voor de aanbevolen apps (zelfde lijst als crates/arnet-core/src/aanbevolen.rs). */
const MOCK_APPS: Record<string, { name: string; purpose: string; license: string }> = {
  "no.mifi.losslesscut": { name: "LosslessCut", purpose: "Video's snel knippen zonder kwaliteitsverlies", license: "GPL-2.0" },
  "org.upscayl.Upscayl": { name: "Upscayl", purpose: "Afbeeldingen scherper en groter maken met AI (lokaal)", license: "AGPL-3.0" },
  "org.onlyoffice.desktopeditors": { name: "ONLYOFFICE", purpose: "Kantoorpakket dat Word, Excel en PowerPoint goed opent", license: "AGPL-3.0" },
  "net.cozic.joplin_desktop": { name: "Joplin", purpose: "Notities en taken, ook versleuteld synchroniseren", license: "AGPL-3.0" },
  "com.logseq.Logseq": { name: "Logseq", purpose: "Kennisbank met gekoppelde notities", license: "AGPL-3.0" },
  "org.olivevideoeditor.Olive": { name: "Olive", purpose: "Videobewerking met tijdlijn en kleurcorrectie", license: "GPL-3.0" },
  "com.chatterino.chatterino": { name: "Chatterino", purpose: "Twitch-chat volgen en modereren", license: "MIT" },
  "dev.zed.Zed": { name: "Zed", purpose: "Snelle code-editor", license: "GPL-3.0" },
  "com.usebruno.Bruno": { name: "Bruno", purpose: "API's testen (alternatief voor Postman)", license: "MIT" },
  "io.podman_desktop.PodmanDesktop": { name: "Podman Desktop", purpose: "Containers beheren met een venster", license: "Apache-2.0" },
  "com.github.PintaProject.Pinta": { name: "Pinta", purpose: "Eenvoudig tekenen en foto's bewerken", license: "MIT" },
  "io.gitlab.adhami3310.Converter": { name: "Switcheroo", purpose: "Afbeeldingen omzetten naar een ander formaat", license: "GPL-3.0" },
  "com.github.huluti.Curtail": { name: "Curtail", purpose: "Afbeeldingen kleiner maken voor het web", license: "GPL-3.0" },
  "org.zotero.Zotero": { name: "Zotero", purpose: "Bronnen verzamelen en citeren", license: "AGPL-3.0" },
  "net.ankiweb.Anki": { name: "Anki", purpose: "Leren met flashcards (herhalen op het juiste moment)", license: "AGPL-3.0" },
  "com.zettlr.Zettlr": { name: "Zettlr", purpose: "Schrijven in Markdown met bronvermelding", license: "GPL-3.0" },
  "com.github.flxzt.rnote": { name: "Rnote", purpose: "Handgeschreven notities en schetsen", license: "GPL-3.0" },
  "fr.natron.Natron": { name: "Natron", purpose: "Compositing en visuele effecten", license: "GPL-2.0" },
  "org.synfig.SynfigStudio": { name: "Synfig Studio", purpose: "2D-animatie", license: "GPL-3.0" },
};
const MOCK_RECOMMENDED: Record<string, string[]> = {
  "e-commerce": ["no.mifi.losslesscut", "org.upscayl.Upscayl", "org.onlyoffice.desktopeditors", "net.cozic.joplin_desktop"],
  creators: ["no.mifi.losslesscut", "org.olivevideoeditor.Olive", "com.chatterino.chatterino", "org.upscayl.Upscayl"],
  developer: ["dev.zed.Zed", "com.usebruno.Bruno", "io.podman_desktop.PodmanDesktop", "net.cozic.joplin_desktop"],
  marketing: ["no.mifi.losslesscut", "org.upscayl.Upscayl", "org.onlyoffice.desktopeditors", "net.cozic.joplin_desktop"],
  business: ["org.onlyoffice.desktopeditors", "net.cozic.joplin_desktop", "com.logseq.Logseq"],
  design: ["org.upscayl.Upscayl", "com.github.PintaProject.Pinta", "io.gitlab.adhami3310.Converter", "com.github.huluti.Curtail"],
  education: ["org.zotero.Zotero", "net.ankiweb.Anki", "net.cozic.joplin_desktop", "com.logseq.Logseq", "com.zettlr.Zettlr", "com.github.flxzt.rnote"],
  media: ["fr.natron.Natron", "org.olivevideoeditor.Olive", "no.mifi.losslesscut", "org.synfig.SynfigStudio"],
};
/** In de demo staat Joplin al geïnstalleerd. */
const mockInstalled = new Set(["net.cozic.joplin_desktop"]);

// --- Growth Commander 10.4: zelfde toets als crates/arnet-core/src/growth_auto.rs ---

function normalCdf(z: number): number {
  const x = Math.abs(z) / Math.SQRT2;
  const t = 1 / (1 + 0.3275911 * x);
  const poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
  const erf = 1 - poly * Math.exp(-x * x);
  return z >= 0 ? 0.5 * (1 + erf) : 0.5 * (1 - erf);
}

export function twoProportionP(c1: number, n1: number, c2: number, n2: number): number | null {
  if (n1 <= 0 || n2 <= 0) return null;
  const pool = (c1 + c2) / (n1 + n2);
  const se = Math.sqrt(pool * (1 - pool) * (1 / n1 + 1 / n2));
  if (se === 0) return 1;
  const z = (c1 / n1 - c2 / n2) / se;
  return Math.min(1, Math.max(0, 2 * (1 - normalCdf(Math.abs(z)))));
}

const nlNum = (x: number, d: number) => x.toFixed(d).replace(".", ",");
const ratePct = (c: number, n: number) => (n === 0 ? 0 : (c * 100) / n);

export function experimentVerdict(variants: ExperimentVariant[], min: number): ExperimentVerdict {
  const none = (state: ExperimentVerdict["state"], text: string): ExperimentVerdict => ({ state, text, p_value: null, winner: null });
  const missing = variants.filter((v) => v.visitors === null).map((v) => v.label);
  if (missing.length)
    return none("geen_gegevens", `Nog geen cijfers voor variant ${missing.join(" en ")}. Deel de experimentlinks en wacht op de volgende GA4-ophaalronde, of vul de cijfers zelf in.`);
  const data = variants.map((v) => ({ l: v.label, n: v.visitors ?? 0, c: v.conversions ?? 0 }));
  const short = data.filter((d) => d.n < min).map((d) => `${d.l} heeft ${d.n} van de ${min}`);
  if (short.length) return none("te_weinig_gegevens", `Nog te weinig bezoekers: variant ${short.join(", ")}. Pas daarna wordt er vergeleken.`);
  const enough = data.every((d) => d.n >= 3 * min);
  const thin = data.filter((d) => d.c < 5 || d.n - d.c < 5).map((d) => d.l);
  if (thin.length) {
    const text = `Te weinig aankopen voor een betrouwbare vergelijking (minimaal 5 per variant; te weinig bij ${thin.join(", ")}).`;
    return enough ? none("geen_verschil", `${text} Ook na 3× de minimale steekproef: er is geen winnaar aan te wijzen.`) : none("te_weinig_gegevens", text);
  }
  const sorted = [...data].sort((a, b) => ratePct(b.c, b.n) - ratePct(a.c, a.n));
  const best = sorted[0];
  const alpha = 0.05 / (data.length - 1);
  const worst = Math.max(0, ...sorted.slice(1).map((o) => twoProportionP(best.c, best.n, o.c, o.n) ?? 1));
  const rates = sorted.map((d) => `${d.l} ${nlNum(ratePct(d.c, d.n), 2)}% (${d.c} van ${d.n})`).join(" · ");
  const tie = sorted.slice(1).some((o) => ratePct(o.c, o.n) >= ratePct(best.c, best.n));
  if (!tie && worst < alpha)
    return { state: "winnaar", text: `Variant ${best.l} wint: ${rates}. Het verschil is significant (p = ${nlNum(worst, 4)}, grens ${nlNum(alpha, 3)}).`, p_value: worst, winner: best.l };
  if (enough) return { state: "geen_verschil", text: `Geen betrouwbaar verschil na 3× de minimale steekproef: ${rates} (p = ${nlNum(worst, 4)}). Kies wat het makkelijkst is.`, p_value: worst, winner: null };
  return { state: "geen_duidelijk_verschil", text: `Nog geen duidelijk verschil: ${rates} (p = ${nlNum(worst, 4)}, nodig: onder ${nlNum(alpha, 3)}). Het experiment loopt door.`, p_value: worst, winner: null };
}

function mockExperimentView(e: Experiment): Experiment {
  const variants = e.variants.map((v) => ({ ...v, rate_pct: v.visitors ? ratePct(v.conversions ?? 0, v.visitors) : null }));
  return { ...e, variants, verdict: experimentVerdict(variants, e.min_per_variant) };
}

// --- Growth Commander: demo-versie van crates/arnet-core/src/growth.rs (zelfde regels, minder bronnen) ---

export const EMPTY_GROWTH_INPUT: GrowthProductInput = {
  shopify_id: null,
  name: "",
  url: "",
  description: "",
  audience: "",
  countries: "NL",
  price_cents: null,
  cost_cents: null,
  shipping_cents: null,
  goal: "verkoop",
  monthly_budget_cents: 0,
};

export const GROWTH_DIAGNOSES: Record<string, string> = {
  aanbod_niet_klaar: "Het product is nog niet klaar om te promoten",
  verlies_per_verkoop: "Elke verkoop kost geld: eerst prijs of kosten aanpassen",
  meting_klopt_niet: "De meting klopt waarschijnlijk niet: eerst de meting repareren",
  klikken_zonder_aankopen: "Mensen klikken, maar kopen niet: kijk naar de productpagina en het aanbod",
  weinig_klikken: "De advertenties worden gezien, maar weinig aangeklikt: test andere beelden en teksten",
  advertenties_onrendabel: "De advertenties kosten meer dan ze aan winst opleveren",
  te_weinig_zichtbaarheid: "Waarschijnlijk te weinig zichtbaarheid: er komen te weinig mensen langs",
  eerst_gegevens: "Te weinig gegevens om te beoordelen: koppel eerst je winkel of vul de gegevens in",
  groeit: "Er wordt verkocht: tijd om te testen wat meer oplevert",
};

const GROWTH_VIDEO = "TikTok, Instagram Reels en YouTube Shorts (dezelfde video)";
/** Zelfde playbooks als crates/arnet-core/src/growth.rs */
export const GROWTH_PLAYBOOKS: Playbook[] = [
  {
    id: "verkoop",
    name: "Meer verkopen",
    goal: "verkoop",
    description: "Laat zien welk probleem het product oplost, hoe het werkt en beantwoord twijfels.",
    cta: "Bekijk {name} via {link}",
    steps: [
      [0, GROWTH_VIDEO, "Probleem → oplossing", "Last van [het probleem]? Zo los je het op met {name}."],
      [2, "Pinterest", "Productfoto in gebruik + korte uitleg", "{name}: [voor wie het is] in één beeld."],
      [4, GROWTH_VIDEO, "Demonstratie (laat het werken zien)", "Zo werkt {name} in 15 seconden."],
      [7, GROWTH_VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord over {name}."],
      [9, "Instagram (post of carrousel)", "Uitleg in 3–5 beelden", "3 dingen die je moet weten voor je {name} koopt."],
      [11, GROWTH_VIDEO, "Achter de schermen", "Zo pakken we {name} voor je in."],
    ],
  },
  {
    id: "lancering",
    name: "Nieuw product lanceren",
    goal: "",
    description: "Aankondigen, onthullen, laten werken en je bestaande klanten (met toestemming) laten weten dat het er is.",
    cta: "Bekijk {name} via {link}",
    steps: [
      [0, GROWTH_VIDEO, "Aankondiging (nog niet alles laten zien)", "Binnenkort: iets nieuws voor [voor wie het is]."],
      [2, GROWTH_VIDEO, "Onthulling", "Dit is {name}."],
      [3, "Pinterest", "Productfoto in gebruik + korte uitleg", "{name}: nieuw, voor [voor wie het is]."],
      [5, GROWTH_VIDEO, "Demonstratie (laat het werken zien)", "Zo werkt {name} in 15 seconden."],
      [8, GROWTH_VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord."],
      [12, "E-mail aan klanten die toestemming gaven", "Korte mail met de link", "Nieuw bij ons: {name}."],
    ],
  },
  {
    id: "bekendheid",
    name: "Meer bekendheid",
    goal: "bekendheid",
    description: "Nuttige en eerlijke inhoud waar mensen je door leren kennen, zonder steeds te verkopen.",
    cta: "Meer van {name}: {link}",
    steps: [
      [0, GROWTH_VIDEO, "Achter de schermen", "Zo maken of kiezen wij {name}."],
      [2, GROWTH_VIDEO, "Tip die ook zonder je product nuttig is", "[Handige tip voor je doelgroep] in 20 seconden."],
      [4, "Pinterest", "Inspiratiebeeld", "{name} in [situatie waarin het gebruikt wordt]."],
      [7, GROWTH_VIDEO, "Ervaring van een klant (met toestemming)", "[Naam klant] gebruikt {name} zo."],
      [9, "Instagram (post of carrousel)", "Uitleg in 3–5 beelden", "3 dingen die je moet weten over [onderwerp]."],
      [12, GROWTH_VIDEO, "Fabel ontkracht", "[Veelgehoorde fabel]? Zo zit het echt."],
    ],
  },
  {
    id: "leads",
    name: "Klanten werven (diensten)",
    goal: "leads",
    description: "Voor diensten en de Marketing-editie: laat zien dat je het probleem begrijpt en nodig uit voor een gesprek.",
    cta: "Plan een kennismaking via {link}",
    steps: [
      [0, GROWTH_VIDEO, "Probleem herkennen", "Herken je dit? [Probleem van je klant]."],
      [2, "LinkedIn (post)", "Praktijkvoorbeeld zonder namen", "Zo hielpen we een [soort klant] met [resultaat, niet overdreven]."],
      [4, GROWTH_VIDEO, "Eén gratis tip", "1 tip voor [doelgroep] die je vandaag kunt gebruiken."],
      [7, "Pinterest", "Checklist als afbeelding", "Checklist: [onderwerp] in 5 stappen."],
      [9, GROWTH_VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord."],
      [12, "LinkedIn (post)", "Uitnodiging voor een kennismaking", "Past {name} bij jou? Plan een kort gesprek."],
    ],
  },
];


function mockGrowthChannels(shopSynced: boolean): GrowthChannel[] {
  return [
    shopSynced
      ? { id: "shopify", name: "Shopify", kind: "meten", status: "verbonden_lezen", note: "Producten, voorraad en bestellingen van 30 dagen; ARNET wijzigt niets" }
      : { id: "shopify", name: "Shopify", kind: "meten", status: "niet_gekoppeld", note: "Koppel je winkel bij Instellingen (alleen lezen)" },
    { id: "meta_ads", name: "Meta Ads (Facebook/Instagram)", kind: "adverteren", status: "niet_gekoppeld", note: "Koppel je advertentieaccount bij Instellingen → Marketing (alleen lezen)" },
    { id: "ga4", name: "Google Analytics 4", kind: "meten", status: "volgt", note: "Bezoekers en conversieratio: koppeling volgt in een latere fase" },
    { id: "search_console", name: "Google Search Console", kind: "meten", status: "volgt", note: "Zoekwoorden en vertoningen in Google: koppeling volgt" },
    { id: "google_ads", name: "Google Ads", kind: "adverteren", status: "volgt", note: "Vraagt een goedgekeurde developer token van Google; volgt" },
    { id: "tiktok_ads", name: "TikTok Ads", kind: "adverteren", status: "volgt", note: "Vraagt goedkeuring van TikTok; volgt" },
    { id: "social", name: "Instagram, LinkedIn (plaatsen)", kind: "organisch", status: "handmatig", note: "ARNET maakt het plan en de video; jij plaatst zelf" },
    { id: "video", name: "ARNET Video", kind: "maken", status: "lokaal", note: "Productvideo's (9:16) en ondertitels op je eigen pc" },
    { id: "utm", name: "UTM-links", kind: "maken", status: "lokaal", note: "Campagnelinks, zodat je in Shopify ziet waar bezoekers vandaan komen" },
    { id: "trends", name: "Trendradar", kind: "meten", status: "lokaal", note: "Stijgers en dalers uit je eigen zoekwoorden en verkopen; externe trends hebben geen gratis officiële API" },
  ];
}

function mockEconomics(p: GrowthProduct, shop: ShopProduct | undefined, costs: Map<string, number>): GrowthEconomics {
  const priceCents = shop?.price_cents ?? p.price_cents;
  const cost = p.cost_cents ?? (p.shopify_id ? (costs.get(p.shopify_id) ?? null) : null);
  const missing = [...(priceCents === null ? ["verkoopprijs"] : []), ...(cost === null ? ["inkoopprijs"] : [])];
  const exVat = priceCents === null ? null : Math.round((priceCents * 100) / 121);
  const fee = priceCents === null ? null : Math.round(priceCents * 0.02);
  const margin = exVat !== null && cost !== null && fee !== null ? exVat - cost - (p.shipping_cents ?? 0) - fee : null;
  return {
    currency: "EUR",
    price_cents: priceCents,
    price_source: shop?.price_cents != null ? "shopify" : p.price_cents !== null ? "handmatig" : null,
    price_ex_vat_cents: exVat,
    cost_cents: cost,
    shipping_cents: p.shipping_cents,
    payment_fee_cents: fee,
    margin_cents: margin,
    margin_pct: margin !== null && exVat ? Math.round((margin * 100) / exVat) : null,
    break_even_cpa_cents: margin !== null && margin > 0 ? margin : null,
    break_even_roas: margin !== null && margin > 0 && priceCents !== null ? Math.round((priceCents / margin) * 100) / 100 : null,
    assumptions: [
      "Prijzen zijn inclusief 21% btw; de marge rekent met de prijs zonder btw",
      "Betaalkosten geschat op 2% van de prijs",
      ...(p.shipping_cents === null ? ["Geen verzendkosten ingevuld: gerekend met €0 (vul ze in als jij de verzending betaalt)"] : []),
    ],
    missing,
  };
}

function mockAnalyze(p: GrowthProduct, shop: ShopProduct | undefined, costs: Map<string, number>): { diagnosis: string; findings: GrowthFinding[] } {
  const e = mockEconomics(p, shop, costs);
  const f: GrowthFinding[] = [];
  const add = (code: string, severity: GrowthFinding["severity"], certainty: GrowthFinding["certainty"], title: string, detail: string, recommendation = "", evidence: GrowthFinding["evidence"] = []) =>
    f.push({ code, severity, certainty, title, detail, evidence, recommendation });
  let notReady = false;
  if (e.margin_cents === null) {
    add("marge_onbekend", "let_op", "geen_gegevens", "Winst per verkoop onbekend", `Ontbreekt: ${e.missing.join(" en ")}. Zonder deze gegevens kan niemand zeggen of adverteren loont.`, "Vul de verkoopprijs en inkoopprijs in (bij dit product, of bij Financiën).");
  } else if (e.margin_cents <= 0) {
    add("marge_negatief", "probleem", "vastgesteld", "Geen winst per verkoop", "Adverteren maakt het verlies alleen groter.", "Verhoog de prijs of verlaag de kosten.");
  } else {
    add("marge", "goed", "vastgesteld", "Winst per verkoop berekend", `Er blijft ${formatCents(e.margin_cents)} per verkoop over.`, "Gebruik deze grens bij elke advertentiebeslissing.");
  }
  if (shop) {
    if (shop.tracks_inventory && (shop.inventory ?? 1) <= 0) {
      notReady = true;
      add("uitverkocht", "probleem", "vastgesteld", "Uitverkocht", "Wie nu via een post of advertentie komt, kan niet kopen.", "Vul de voorraad aan of pauzeer de promotie.", [
        { source: "Shopify", metric: "voorraad", value: String(shop.inventory ?? 0), period: "nu", as_of: null },
      ]);
    }
    add("geen_verkopen", "let_op", "vastgesteld", "Geen verkopen in 30 dagen", "Er zijn in deze periode geen betaalde bestellingen met dit product.", "", [
      { source: "Shopify", metric: "verkochte stuks", value: "0", period: "laatste 30 dagen", as_of: null },
    ]);
  } else {
    add("winkel_onbekend", "info", "geen_gegevens", "Winkelgegevens ontbreken", "Dit product is niet aan Shopify gekoppeld: verkopen, voorraad en foto's zijn onbekend.", "Koppel je Shopify-winkel bij Instellingen en voeg het product toe vanuit Shopify.");
  }
  add("ads_onbekend", "info", "geen_gegevens", "Geen advertentiecijfers", "Er is geen advertentieaccount gekoppeld (of je adverteert niet). Weergaven, klikken en advertentiekosten zijn onbekend.", "Adverteer je op Meta? Koppel het account (alleen lezen) bij Instellingen → Marketing.");
  add("bezoekers_onbekend", "info", "geen_gegevens", "Bezoekers en conversieratio onbekend", "ARNET heeft nog geen koppeling met Google Analytics of de Shopify-statistieken.", "Volgt in een latere fase. Gebruik tot die tijd UTM-links (Marketing).");
  const diagnosis = notReady ? "aanbod_niet_klaar" : e.margin_cents !== null && e.margin_cents <= 0 ? "verlies_per_verkoop" : shop ? "te_weinig_zichtbaarheid" : "eerst_gegevens";
  if (diagnosis === "te_weinig_zichtbaarheid") {
    add("zichtbaarheid", "let_op", "vermoeden", "Waarschijnlijk te weinig zichtbaarheid", "Het product is online en klaar, maar er is in 30 dagen niets verkocht. Zeker weten kan pas met bezoekerscijfers.", "Begin met het plan zonder budget.");
  }
  return { diagnosis, findings: f };
}

export function createMockBackend(editionId = "e-commerce"): Backend {
  const edition = mockEdition(editionId);
  let utmLinks: UtmLink[] = [];
  const vatFiled = new Map<string, { filed_at: string; payable: number; snapshot: Record<string, number> }>();
  let utmId = 0;
  let journals: (LedgerEntry & { journal_id: number })[] = [];
  const glKind = (code: string): AccountKind => GL_ACCOUNTS.find((a) => a[0] === code)?.[2] ?? "kosten";
  const glName = (code: string) => GL_ACCOUNTS.find((a) => a[0] === code)?.[1] ?? `Onbekende rekening ${code}`;
  const natural = (kind: AccountKind, d: number, c: number) => (kind === "activa" || kind === "kosten" ? d - c : c - d);
  const glEntries = (until: string): LedgerEntry[] =>
    [
      ...ledger.filter((t) => t.day <= until).map((t) => ({ day: t.day, description: t.description, source: "kasboek", journal_id: null, lines: cashbookLines(t.kind, t.category, t.gross_cents, t.vat_cents, t.vat_code, t.source) })),
      ...purchases
        .filter((p) => p.paid_at && p.paid_at.slice(0, 10) <= until)
        .map((p) => {
          const total = purchaseView(p).total_cents;
          return { day: p.paid_at!.slice(0, 10), description: `Betaald: inkoopfactuur ${p.number}`, source: "inkoop-betaald", journal_id: null, lines: [{ account: "1600", debit_cents: total, credit_cents: 0 }, { account: "1100", debit_cents: 0, credit_cents: total }] };
        }),
      ...journals.filter((j) => j.day <= until),
    ].sort((a, b) => a.day.localeCompare(b.day));
  const glTotals = (from: string, until: string): AccountTotal[] => {
    const m = new Map<string, [number, number]>();
    for (const e of glEntries(until).filter((e) => !from || e.day >= from))
      for (const l of e.lines) {
        const t = m.get(l.account) ?? [0, 0];
        m.set(l.account, [t[0] + l.debit_cents, t[1] + l.credit_cents]);
      }
    return [...m.entries()]
      .sort((a, b) => a[0].localeCompare(b[0]))
      .map(([account, [d, c]]) => ({ account, name: glName(account), kind: glKind(account), debit_cents: d, credit_cents: c, balance_cents: natural(glKind(account), d, c) }));
  };
  let bankTxs: (BankTx & { key: string })[] = [];
  const bankBooked = new Set<number>();
  const normNum = (t: string) => t.replace(/[^a-z0-9]/gi, "").toLowerCase();
  const bankView = (t: BankTx & { key: string }): BankTx => {
    const inv = t.invoice_id !== null ? invoices.find((i) => i.id === t.invoice_id) : undefined;
    const { key: _key, ...rest } = t;
    const pur = t.purchase_id !== null ? purchases.find((p) => p.id === t.purchase_id && p.paid_at) : undefined;
    return { ...rest, invoice_id: inv ? inv.id : null, invoice_number: inv?.number ?? null, purchase_id: pur ? pur.id : null, purchase_label: pur ? `${relations.find((r) => r.id === pur.relation_id)?.name ?? "?"} ${pur.number}` : null, booked: bankBooked.has(t.id) };
  };
  const bankDone = (t: BankTx) => t.invoice_id !== null || t.purchase_id !== null || t.booked;
  type StoredPurchase = Omit<Purchase, "supplier" | "supplier_iban" | "net_cents" | "vat_cents" | "total_cents" | "overdue">;
  let purchases: StoredPurchase[] = [];
  const purchaseView = (p: StoredPurchase): Purchase => {
    const rel = relations.find((r) => r.id === p.relation_id);
    const today = new Date().toISOString().slice(0, 10);
    return {
      ...p,
      lines: p.lines.map((l) => ({ ...l })),
      supplier: rel?.name ?? "?",
      supplier_iban: rel?.iban ?? "",
      net_cents: p.lines.reduce((s, l) => s + l.net_cents, 0),
      vat_cents: p.lines.reduce((s, l) => s + l.vat_cents, 0),
      total_cents: p.lines.reduce((s, l) => s + l.net_cents + (isReverseCharge(l.vat_code) ? 0 : l.vat_cents), 0),
      overdue: !p.paid_at && p.due_date < today,
    };
  };
  const openPurchases = () => purchases.filter((p) => !p.paid_at).map(purchaseView).sort((a, b) => a.due_date.localeCompare(b.due_date) || a.id - b.id);
  let relations: Relation[] = [];
  let quotes: (Omit<Quote, "relation_name" | "totals" | "expired"> & { created_at: string })[] = [];
  const relationCheck = (r: RelationInput, id: number) => {
    if (!["klant", "leverancier", "beide"].includes(r.kind)) throw "Kies klant, leverancier of beide";
    if (!r.name.trim()) throw "Vul de naam in";
    if (r.email.trim() && !/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(r.email.trim())) throw "Ongeldig e-mailadres";
    if (r.kvk.trim() && !/^\d{8}$/.test(r.kvk.replace(/\s/g, ""))) throw "Een KvK-nummer heeft 8 cijfers";
    if (r.payment_days < 0 || r.payment_days > 120) throw "De betaaltermijn is 0 tot 120 dagen";
    if (relations.some((x) => x.id !== id && x.name.toLowerCase() === r.name.trim().toLowerCase())) throw `Er is al een relatie met de naam '${r.name.trim()}'`;
    return { ...r, name: r.name.trim(), kvk: r.kvk.replace(/\s/g, ""), vat_id: r.vat_id.replace(/[\s.]/g, "").toUpperCase(), iban: r.iban.replace(/\s/g, "").toUpperCase() };
  };
  const quoteView = (q: (typeof quotes)[number]): Quote => {
    const invoice_id = q.invoice_id !== null && invoices.some((i) => i.id === q.invoice_id) ? q.invoice_id : null;
    const status = q.status === "gefactureerd" && invoice_id === null ? "geaccepteerd" : q.status;
    return {
      ...q,
      invoice_id,
      status,
      relation_name: relations.find((r) => r.id === q.relation_id)?.name ?? "?",
      totals: invoiceTotals(q.lines),
      expired: status === "verstuurd" && q.valid_until < new Date().toISOString().slice(0, 10),
    };
  };
  const quoteCheck = (q: NewQuote) => {
    const rel = relations.find((r) => r.id === q.relation_id);
    if (!rel) throw "Relatie niet gevonden";
    if (rel.archived) throw "Deze relatie is gearchiveerd";
    if (rel.kind === "leverancier") throw `'${rel.name}' staat als leverancier, niet als klant`;
    if (!q.title.trim()) throw "Geef de offerte een titel (max. 120 tekens)";
    if (q.valid_days < 1 || q.valid_days > 365) throw "Een offerte is 1 tot 365 dagen geldig";
    if (!q.lines.length) throw "Een offerte heeft 1 tot 50 regels";
    if (q.lines.some((l) => !l.description.trim())) throw "Elke regel heeft een omschrijving nodig (max. 120 tekens)";
    if (q.lines.some((l) => !(l.quantity >= 1))) throw "Het aantal moet tussen 1 en 100.000 liggen";
    if (q.lines.some((l) => !(l.unit_cents > 0))) throw "De prijs moet groter zijn dan 0";
    try {
      checkReverseCharge(q.lines, rel.vat_id);
    } catch (e) {
      throw rel.vat_id ? e : `${e}. Vul het btw-nummer van '${rel.name}' in bij Relaties`;
    }
  };
  const plusDays = (day: string, n: number) => {
    const d = new Date(`${day}T12:00:00`);
    d.setDate(d.getDate() + n);
    return d.toISOString().slice(0, 10);
  };
  let timeEntries: TimeEntry[] = [];
  let timeId = 0;
  let timer: RunningTimer | null = null;
  const liveInvoice = (id: number | null) => (id !== null && invoices.some((i) => i.id === id) ? id : null);
  const entriesNow = () => timeEntries.map((e) => ({ ...e, invoice_id: liveInvoice(e.invoice_id) }));
  const addEntry = (e: NewTimeEntry): TimeEntry => {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(e.day)) throw "Ongeldige datum";
    if (!e.client.trim()) throw "Vul de klant in";
    if (e.minutes < 1 || e.minutes > 1440) throw "Een registratie is minimaal 1 minuut en maximaal 24 uur";
    if (e.rate_cents < 0 || e.rate_cents > 1_000_000) throw "Het uurtarief moet tussen €0 en €10.000 liggen";
    const saved = { ...e, client: e.client.trim(), project: e.project.trim(), description: e.description.trim(), id: ++timeId, invoice_id: null };
    timeEntries.push(saved);
    return { ...saved };
  };
  let settings: Settings = {
    ai_provider: "ollama",
    ai_model: "",
    ollama_url: "http://localhost:11434",
    supabase_url: "",
    demo_mode: true,
    shopify_shop: "",
    shopify_client_id: "",
    whatsapp_phone: "",
    notify_desktop: true,
    quiet_from: 22,
    quiet_until: 8,
    notify_approvals: true,
    notify_budget: true,
    notify_sales: true,
    notify_stock: true,
    notify_briefing: true,
    notify_tax: true,
    company_name: "",
    company_address: "",
    company_kvk: "",
    company_vat_id: "",
    company_iban: "",
    company_email: "",
    invoice_payment_days: 14,
    smtp_host: "",
    smtp_port: 587,
    smtp_username: "",
    support_enabled: false,
    imap_host: "",
    imap_port: 993,
    support_ai: false,
    notify_support: true,
    meta_ad_account_id: "",
    youtube_client_id: "",
    ga4_property_id: "",
    search_console_site: "",
    stop_loss_cents: 0,
    stop_loss_min_roas_pct: 100,
    stop_loss_auto_pause: false,
    growth_mode: "adviseur",
    growth_autopilot_max_per_day: 1,
    tiktok_client_key: "",
    pinterest_app_id: "",
    pinterest_sandbox: true,
    marketing_ai: false,
    notify_marketing: true,
    dropship_stale_days: 2,
    dropship_min_margin_pct: 15,
    promised_delivery_days: 10,
    notify_dropship: true,
    obs_enabled: false,
    obs_url: "ws://127.0.0.1:4455",
    twitch_channel: "",
    notify_stream: true,
    subtitle_model: "base",
  };
  const installedModels = new Set<string>();
  const CHECKLIST = [
    "Licht en camera getest",
    "Microfoon getest",
    "Producten klaar om te laten zien",
    "Link naar de winkel in de beschrijving",
    "Telefoon op stil",
    "OBS: opnemen staat aan (nodig voor clips)",
  ];
  const streams: PlannedStream[] = [];
  const markers: StreamMarker[] = [];
  /** Nep-OBS: na "Nu controleren" is OBS verbonden en neemt al 95 seconden op. */
  let obsChecked = false;
  const SESSION = "2026-10-21T18:00:00Z";
  const obsStatus = (): ObsStatus => {
    const on = settings.obs_enabled && obsChecked;
    return {
      enabled: settings.obs_enabled,
      connected: on,
      streaming: on,
      recording: on,
      stream_secs: on ? 600 : 0,
      record_secs: on ? 95 + markers.length * 30 : 0,
      dropped_pct: 0,
      congestion: 0,
      record_dir: on ? "/home/gebruiker/Video's" : null,
      session: on ? SESSION : null,
      last_check: on ? now() : null,
      last_error: settings.obs_enabled && !obsChecked ? null : null,
    };
  };
  const chatMessages = () =>
    settings.twitch_channel
      ? [
          { id: 3, user: "spambot", text: "FREE FOLLOWERS www.spam.xyz", kind: "spam" as const, at: now() },
          { id: 2, user: "jan", text: "Hoeveel kost de yogamat?", kind: "vraag" as const, at: now() },
          { id: 1, user: "els", text: "mooie kleur!", kind: "normaal" as const, at: now() },
        ]
      : [];
  const VIDEO_DIR = "/home/gebruiker/Video's/ARNET";
  const videos: VideoFile[] = [];
  const addVideo = (name: string) => {
    const v = { path: `${VIDEO_DIR}/${name}`, name, size_bytes: 2_400_000, modified: now() };
    videos.unshift(v);
    return v;
  };
  const suppliers = new Map<string, Supplier>();
  const orderedAt = new Map<string, { at: string; note: string }>();
  /** Voorbeeld: betaalde bestelling van 3 dagen geleden die nog verzonden moet worden. */
  const openOrderCreated = new Date(Date.now() - 3 * 86_400_000).toISOString();
  const dropshipOrders = (): OpenOrder[] => {
    if (!shopSynced) return [];
    const s = suppliers.get("1");
    const o = orderedAt.get("1004");
    const state = o ? "besteld" : 3 >= settings.dropship_stale_days ? "stil" : "nog_bestellen";
    return [
      {
        id: "1004",
        name: "#1004",
        created_at: openOrderCreated,
        age_days: 3,
        fulfillment_status: "UNFULFILLED",
        lines: [{ product_id: "1", title: "Bamboe telefoonhoes", sku: "BTH-01", quantity: 2, supplier: s?.supplier ?? null, url: s?.url || null, cost_cents: costs.get("1") ?? null }],
        ordered_at: o?.at ?? null,
        note: o?.note ?? "",
        state,
        warning: state === "stil" ? "Bestelling #1004 is 3 dagen geleden betaald en nog niet bij de leverancier besteld" : null,
      },
    ];
  };
  let adsSynced = false;
  const marketingOverview = (): MarketingOverview => {
    if (!adsSynced) return { account: null, campaigns: [], spend_cents: 0, value_cents: 0, store_revenue_cents: null, blended_roas: null, advice: [] };
    const campaigns = [
      { id: "c2", name: "Bamboe retargeting", status: "ACTIVE", daily_budget_cents: 500, spend_cents: 2550, clicks: 35, purchases: 4, value_cents: 9980, roas: 9980 / 2550 },
      { id: "c1", name: "Zomeractie", status: "ACTIVE", daily_budget_cents: 1000, spend_cents: 2500, clicks: 60, purchases: 1, value_cents: 995, roas: 995 / 2500 },
    ];
    return {
      account: { account_id: settings.meta_ad_account_id, name: "Testadvertenties", currency: "EUR", spend_cap_cents: null, last_sync: now(), last_error: null },
      campaigns,
      spend_cents: 5050,
      value_cents: 10975,
      store_revenue_cents: shopSynced ? 4990 : null,
      blended_roas: shopSynced ? 4990 / 5050 : null,
      advice: [
        { campaign_id: "c1", kind: "pauzeren", text: 'Campagne "Zomeractie" kostte €25,00 en leverde €9,95 op in 7 dagen (ROAS 0,4). Overweeg te pauzeren of de advertentie aan te passen.' },
        { campaign_id: "c2", kind: "verhogen", text: 'Campagne "Bamboe retargeting" leverde €99,80 op voor €25,50 (ROAS 3,9). Overweeg het budget met hooguit 20% te verhogen (dagbudget van €5,00 naar hooguit €6,00).' },
      ],
    };
  };
  const support: SupportMessage[] = [];
  const supportApprovals = new Map<number, number>();
  let supportChecked = false;
  const invoices: Invoice[] = [];
  /** Goedkeuring → factuur. In de echte app verstuurt de agent-runtime na goedkeuren. */
  const invoiceApprovals = new Map<number, number>();
  const missing = () => {
    const m: string[] = [];
    if (!settings.company_name) m.push("bedrijfsnaam");
    if (!settings.company_address) m.push("adres");
    if (!settings.company_kvk) m.push("KvK-nummer");
    if (!settings.company_vat_id) m.push("btw-nummer");
    if (!settings.company_iban) m.push("IBAN");
    if (!settings.company_email) m.push("e-mailadres");
    if (!settings.smtp_host || !settings.smtp_username || !secrets.has("smtp_password")) m.push("e-mailserver (SMTP)");
    return m;
  };
  let shopSynced = false;
  const costs = new Map<string, number>();
  const ledger: Transaction[] = [];
  const quarterRange = (q: string) => {
    const [y, n] = q.split("-Q").map(Number);
    const first = new Date(Date.UTC(y, (n - 1) * 3, 1));
    const last = new Date(Date.UTC(y, n * 3, 0));
    const deadline = new Date(Date.UTC(y, n * 3 + 1, 0));
    const iso = (d: Date) => d.toISOString().slice(0, 10);
    return { from: iso(first), until: iso(last), deadline: iso(deadline) };
  };
  const financeOverview = (): FinanceOverview => {
    const days = Array.from({ length: 30 }, (_, i) => {
      const d = new Date();
      d.setDate(d.getDate() - (29 - i));
      return { day: d.toISOString().slice(0, 10), revenue_cents: 0, orders: 0, spend_cents: 0 };
    });
    if (!shopSynced) {
      return {
        currency: "EUR",
        last_sync: null,
        days,
        revenue_cents: 0,
        orders: 0,
        spend_cents: 0,
        gross_profit_cents: null,
        products: [],
        products_without_cost: 0,
        forecast: { avg_daily_cents: 0, next_7_cents: 0, next_30_cents: 0, trend_pct: null },
      };
    }
    days[28].revenue_cents = 10000;
    days[28].orders = 1;
    days[29].revenue_cents = 4990;
    days[29].orders = 1;
    const lines = [
      { product_id: "1", title: "Bamboe telefoonhoes", units: 2, revenue_cents: 4990 },
      { product_id: "2", title: "Yogamat Pro", units: 2, revenue_cents: 7800 },
    ];
    const products = lines.map((l) => {
      const cost = costs.get(l.product_id) ?? null;
      const profit = cost === null ? null : l.revenue_cents - cost * l.units;
      return {
        ...l,
        cost_cents: cost,
        profit_cents: profit,
        margin_pct: profit === null ? null : Math.trunc((profit * 100) / l.revenue_cents),
      };
    });
    const known = products.filter((p) => p.profit_cents !== null);
    return {
      currency: "EUR",
      last_sync: now(),
      days,
      revenue_cents: 14990,
      orders: 2,
      spend_cents: 0,
      gross_profit_cents: known.length ? known.reduce((sum, p) => sum + (p.profit_cents ?? 0), 0) : null,
      products,
      products_without_cost: products.length - known.length,
      forecast: { avg_daily_cents: 714, next_7_cents: 4998, next_30_cents: 21420, trend_pct: null },
    };
  };
  const notifications: Notification[] = [
    {
      id: 1,
      kind: "briefing",
      text: "Briefing van de CEO-agent:\nGoedemorgen. 2 goedkeuringen wachten op je.",
      created_at: new Date().toISOString(),
      status: "verstuurd",
      sent_at: new Date().toISOString(),
      channels: "bureaublad",
      attempts: 1,
      error: null,
    },
    {
      id: 2,
      kind: "goedkeuring",
      text: "Goedkeuring nodig — Marketing: Meta Ads-dagbudget verhogen (€30,00) [demo]",
      created_at: new Date().toISOString(),
      status: "wacht",
      sent_at: null,
      channels: null,
      attempts: 0,
      error: null,
    },
  ];
  const emptySummary = (): ShopSummary => ({
    shop_name: null,
    currency: null,
    last_sync: null,
    last_error: null,
    revenue_today_cents: 0,
    orders_today: 0,
    revenue_last_7_days: [0, 0, 0, 0, 0, 0, 0],
    low_stock: [],
    product_count: 0,
  });
  const syncedSummary = (): ShopSummary => ({
    shop_name: "Testwinkel",
    currency: "EUR",
    last_sync: now(),
    last_error: null,
    revenue_today_cents: 4990,
    orders_today: 1,
    revenue_last_7_days: [0, 0, 0, 0, 0, 10000, 4990],
    low_stock: ["Bamboe telefoonhoes"],
    product_count: 2,
  });
  const shopProducts: ShopProduct[] = [
    { id: "1", title: "Bamboe telefoonhoes", status: "ACTIVE", inventory: 3, tracks_inventory: true, price_cents: 2495 },
    { id: "2", title: "Yogamat Pro", status: "ACTIVE", inventory: 40, tracks_inventory: true, price_cents: 3900 },
  ];
  const secrets = new Set<SecretName>();
  let stop: EmergencyStop = { active: false, since: null, reason: null };
  const log: LogEntry[] = [];
  const now = () => new Date().toISOString();
  const append = (action: string, detail: string, actor = "gebruiker") => log.push({ time: now(), actor, action, detail });
  const growth = {
    products: [] as GrowthProduct[],
    runs: [] as GrowthRun[],
    findings: new Map<number, GrowthFinding[]>(),
    plan: [] as (GrowthPlanItem & { product_id: number })[],
    assets: [] as GrowthAsset[],
    pubs: [] as GrowthPublication[],
    youtube: null as YoutubeAccount | null,
    tiktok: null as TiktokAccount | null,
    pinterest: null as PinterestAccount | null,
    lessons: [] as Lesson[],
    measureConnected: false,
    measureSynced: false,
    adActions: [] as AdAction[],
    experiments: [] as Experiment[],
    nextId: 0,
    nextRun: 0,
    nextItem: 0,
  };

  /** Plaatsing voorstellen (TikTok/Pinterest): goedkeuring vragen, nog niets plaatsen. */
  function mockPropose(asset: GrowthAsset, platform: GrowthPlatform, title: string, description: string, privacy: "private" | "public", target: string | null, link: string | null, approvalTitle: string, detail: string): GrowthPublication {
    const busy = growth.pubs.find((x) => x.asset_id === asset.id && x.platform === platform && !["afgewezen", "mislukt"].includes(x.status));
    if (busy) throw `Dit bestand staat al op de lijst voor ${platform === "tiktok" ? "TikTok" : "Pinterest"} (status: ${busy.status}); het gaat er niet twee keer op`;
    const a: Approval = {
      id: approvals.length + 600,
      task_id: 0,
      agent_id: "growth",
      agent_name: "Growth Commander",
      kind: "actie",
      title: approvalTitle,
      detail,
      amount_cents: null,
      platform: null,
      platform_label: null,
      status: "wacht",
      reason: null,
      created_at: now(),
      decided_at: null,
      decided_by: null,
      executed_at: null,
    };
    approvals.unshift(a);
    const pub: GrowthPublication = {
      id: ++growth.nextItem,
      product_id: asset.product_id,
      asset_id: asset.id,
      plan_item_id: asset.plan_item_id,
      platform,
      title,
      description,
      privacy,
      status: "wacht_op_goedkeuring",
      approval_id: a.id,
      external_id: null,
      url: null,
      platform_status: null,
      views: null,
      likes: null,
      comments: null,
      stats_at: null,
      error: null,
      created_at: now(),
      published_at: null,
      auto: false,
      target,
      link,
    };
    growth.pubs.unshift(pub);
    append("Goedkeuring gevraagd", a.title, "Growth Commander");
    return { ...pub };
  }

  const agents: Agent[] = [
    { id: "ceo", name: "CEO", role: "Verdeelt taken en bewaakt prestaties", phase: 3, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "growth", name: "Growth Commander", role: "Zichtbaarheid en groei: onderzoek, diagnose, plan en meten (eerst alleen advies)", phase: 10, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "assistent", name: "Executive Assistant", role: "Briefings en meldingen via WhatsApp en het bureaublad", phase: 5, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "klantenservice", name: "Klantenservice", role: "E-mail en chat beantwoorden", phase: 6, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "facturatie", name: "Facturatie", role: "Facturen maken, versturen en herinneringen", phase: 6, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "boekhouding", name: "Boekhouding", role: "Transacties categoriseren en btw-overzicht NL/EU", phase: 6, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "finance", name: "Finance", role: "Cashflow, winst per product en prognoses", phase: 6, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "shopify", name: "Shopify", role: "Producten, voorraad en bestellingen (alleen lezen)", phase: 4, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "marketing", name: "Marketing", role: "Advertenties en campagnes", phase: 6, auto_limit_cents: 0, hard_limit_cents: 10_000, kpi: { ...kpi(), done: 3, open: 1 }, signal: null },
    {
      id: "dropshipping",
      name: "Dropshipping",
      role: "Productonderzoek en leveranciers",
      phase: 6,
      auto_limit_cents: 0,
      hard_limit_cents: 2_500,
      kpi: { ...kpi(), done: 1, failed: 3, failure_rate: 0.75 },
      signal: "Dropshipping onderpresteert: 75% van de taken mislukt (3 van 4).",
    },
    { id: "video", name: "Video-editing", role: "Knippen, ondertitels en shorts/reels uit lange video's", phase: 6, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "stream", name: "Stream-assistent", role: "Planning, chatmoderatie en clips", phase: 6, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
  ];
  const platforms: Platform[] = [{ platform: "meta_ads", label: "Meta Ads", hard_limit_cents: null, spent_today_cents: 0 }];
  const tasks: Task[] = [
    { id: 2, agent_id: "marketing", agent_name: "Marketing", title: "Campagne analyseren", detail: "", status: "wacht_op_goedkeuring", demo: true, result: null, created_at: now(), updated_at: now() },
    { id: 1, agent_id: "dropshipping", agent_name: "Dropshipping", title: "Leverancier zoeken", detail: "", status: "mislukt", demo: true, result: "Geen reactie", created_at: now(), updated_at: now() },
  ];
  const approvals: Approval[] = [
    {
      id: 1,
      task_id: 2,
      agent_id: "marketing",
      agent_name: "Marketing",
      kind: "uitgave",
      title: "Meta Ads-dagbudget verhogen",
      detail: "Rendement 34% boven doel.",
      amount_cents: 3_000,
      platform: "meta_ads",
      platform_label: "Meta Ads",
      status: "wacht",
      reason: null,
      created_at: now(),
      decided_at: null,
      decided_by: null,
      executed_at: null,
    },
  ];

  return {
    async getEdition() {
      return edition;
    },
    async getSettings() {
      return { ...settings };
    },
    async saveSettings(next) {
      if (!["adviseur", "geassisteerd", "autopilot"].includes(next.growth_mode)) throw "Onbekende werkstand voor Groei: kies adviseur, geassisteerd of autopilot";
      if (next.growth_autopilot_max_per_day < 0 || next.growth_autopilot_max_per_day > 5) throw "Autopilot: het aantal video's per dag ligt tussen 0 en 5";
      if (next.pinterest_app_id && !/^\d{1,30}$/.test(next.pinterest_app_id)) throw "Het Pinterest app-ID bestaat alleen uit cijfers (developers.pinterest.com → My apps)";
      if (/\s/.test(next.tiktok_client_key)) throw "De TikTok client key bestaat uit letters en cijfers, zonder spaties (developers.tiktok.com → je app)";
      if (next.supabase_url && !next.supabase_url.startsWith("https://")) {
        throw "Supabase-adres moet beginnen met https://";
      }
      if (next.whatsapp_phone && !/^\+\d{8,15}$/.test(next.whatsapp_phone.replace(/[\s()-]/g, ""))) {
        throw "WhatsApp-nummer moet beginnen met + en de landcode, bijv. +31612345678";
      }
      const changes: string[] = [];
      if (next.ai_provider !== settings.ai_provider)
        changes.push(`AI-aanbieder: ${settings.ai_provider} → ${next.ai_provider}`);
      if (next.ai_model !== settings.ai_model)
        changes.push(`AI-model: ${settings.ai_model || "(leeg)"} → ${next.ai_model || "(leeg)"}`);
      if (next.demo_mode !== settings.demo_mode)
        changes.push(`Demo-modus: ${settings.demo_mode ? "aan" : "uit"} → ${next.demo_mode ? "aan" : "uit"}`);
      if (next.ollama_url !== settings.ollama_url)
        changes.push(`Ollama-adres: ${settings.ollama_url} → ${next.ollama_url}`);
      if (next.shopify_shop !== settings.shopify_shop)
        changes.push(`Shopify-winkel: ${settings.shopify_shop || "(leeg)"} → ${next.shopify_shop || "(leeg)"}`);
      if (next.whatsapp_phone !== settings.whatsapp_phone)
        changes.push(`WhatsApp-nummer: ${settings.whatsapp_phone || "(leeg)"} → ${next.whatsapp_phone || "(leeg)"}`);
      if (next.supabase_url !== settings.supabase_url)
        changes.push(`Supabase-adres: ${settings.supabase_url || "(leeg)"} → ${next.supabase_url || "(leeg)"}`);
      if (next.growth_mode !== settings.growth_mode) changes.push(`Groei: werkstand: ${settings.growth_mode} → ${next.growth_mode}`);
      if (next.growth_autopilot_max_per_day !== settings.growth_autopilot_max_per_day)
        changes.push(`Groei: autopilot video's per dag: ${settings.growth_autopilot_max_per_day} → ${next.growth_autopilot_max_per_day}`);
      changes.forEach((c) => append("Instelling gewijzigd", c));
      settings = { ...next };
      return changes;
    },
    async secretStatus() {
      return (Object.keys(SECRET_LABELS) as SecretName[]).map((name) => ({
        name,
        label: SECRET_LABELS[name],
        stored: secrets.has(name),
      }));
    },
    async setSecret(name, value) {
      if (!value.trim()) throw "De sleutel is leeg";
      secrets.add(name);
      append("Sleutel opgeslagen in keyring", SECRET_LABELS[name]);
    },
    async deleteSecret(name) {
      secrets.delete(name);
      append("Sleutel verwijderd uit keyring", SECRET_LABELS[name]);
    },
    async getEmergencyStop() {
      return { ...stop };
    },
    async setEmergencyStop(active, reason) {
      stop = active
        ? { active, since: now(), reason: reason.trim() || "Geen reden opgegeven" }
        : { active: false, since: null, reason: null };
      append(active ? "Noodstop geactiveerd" : "Noodstop opgeheven", active ? stop.reason ?? "" : reason.trim());
      return { ...stop };
    },
    async readLog(limit) {
      return [...log].reverse().slice(0, limit);
    },
    async checkOllama() {
      return { ok: false, message: "Voorbeeldweergave: geen verbinding met Ollama", models: [] };
    },
    async testSupabase() {
      return { ok: false, message: "Voorbeeldweergave: geen verbinding met Supabase", models: [] };
    },
    async listAgents() {
      return agents.filter((a) => edition.agents.includes(a.id)).map((a) => ({ ...a, kpi: { ...a.kpi } }));
    },
    async setAgentLimits(agentId, autoLimitCents, hardLimitCents) {
      const a = agents.find((x) => x.id === agentId);
      if (!a) throw `Onbekende agent: ${agentId}`;
      if (hardLimitCents !== null && autoLimitCents > hardLimitCents)
        throw "De automatische limiet mag niet hoger zijn dan de harde limiet";
      a.auto_limit_cents = autoLimitCents;
      a.hard_limit_cents = hardLimitCents;
      append("Limieten gewijzigd", a.name);
      return { ...a };
    },
    async listPlatforms() {
      return platforms.map((p) => ({ ...p }));
    },
    async setPlatformLimit(platform, hardLimitCents) {
      const p = platforms.find((x) => x.platform === platform);
      if (!p) throw `Onbekend platform: ${platform}`;
      p.hard_limit_cents = hardLimitCents;
      append("Platformlimiet gewijzigd", p.label);
    },
    async listTasks(limit) {
      return tasks.slice(0, limit).map((t) => ({ ...t }));
    },
    async listApprovals(status, limit) {
      return approvals.filter((a) => status === null || a.status === status).slice(0, limit).map((a) => ({ ...a }));
    },
    async decideApproval(id, approve) {
      const a = approvals.find((x) => x.id === id);
      if (!a) throw `Goedkeuring ${id} bestaat niet`;
      if (a.status !== "wacht") throw "Deze goedkeuring is al afgehandeld";
      a.status = approve ? "goedgekeurd" : "afgewezen";
      a.decided_at = now();
      a.decided_by = "gebruiker";
      const t = tasks.find((x) => x.id === a.task_id);
      if (t) t.status = approve ? "bezig" : "afgewezen";
      append(approve ? "Goedgekeurd" : "Afgewezen", `${a.agent_name} — ${a.title}`);
      const sm = support.find((x) => x.id === supportApprovals.get(a.id));
      if (sm) {
        sm.status = approve ? "beantwoord" : "concept";
        if (approve) {
          sm.replied_at = now();
          append("Antwoord verstuurd", `Antwoord verstuurd aan ${sm.from_addr} — Re: ${sm.subject}`, "Klantenservice");
        } else sm.error = "Versturen afgewezen";
      }
      const aa = growth.adActions.find((x) => x.approval_id === a.id);
      if (aa) {
        // Demo: de echte app pauzeert via de agent-runtime en controleert de status bij Meta.
        Object.assign(aa, approve ? { status: "uitgevoerd", verified_status: "PAUSED (demo)", executed_at: now() } : { status: "afgewezen" });
      }
      const gp = growth.pubs.find((x) => x.approval_id === a.id);
      if (gp && approve) {
        // Demo: de echte app plaatst via de agent-runtime en bevestigt met het ID van het platform.
        if (gp.platform === "tiktok") {
          Object.assign(gp, { status: "geplaatst", external_id: `DEMO-${gp.id}`, platform_status: "PUBLISH_COMPLETE (demo)", published_at: now() });
          append("Video geplaatst op TikTok (demo)", gp.title, "Growth Commander");
        } else if (gp.platform === "pinterest") {
          Object.assign(gp, { status: "geplaatst", external_id: `DEMO-${gp.id}`, url: `https://www.pinterest.com/pin/DEMO-${gp.id}/`, platform_status: "aangemaakt (demo)", published_at: now() });
          append("Pin geplaatst op Pinterest (demo)", gp.title, "Growth Commander");
        } else {
          Object.assign(gp, { status: "geplaatst", external_id: "DEMO-ID", url: "https://www.youtube.com/watch?v=DEMO-ID", platform_status: "demo / private", published_at: now() });
          append("Video geplaatst op YouTube (demo)", gp.title, "Growth Commander");
        }
      } else if (gp) {
        gp.status = "afgewezen";
      }
      const inv = invoices.find((x) => x.id === invoiceApprovals.get(a.id));
      if (inv && approve) {
        const sent = invoices.filter((x) => x.number).length;
        inv.number = `${new Date().getFullYear()}-${String(sent + 1).padStart(4, "0")}`;
        inv.status = "verstuurd";
        inv.issue_date = now().slice(0, 10);
        inv.sent_at = now();
        append("Factuur verstuurd", `Factuur ${inv.number} aan ${inv.customer_email}`, "Facturatie");
      } else if (inv) {
        inv.status = "concept";
        inv.error = "Versturen afgewezen";
      }
      return { ...a };
    },
    async runtimeStatus() {
      return { alive: false, status: null };
    },
    async latestBriefing() {
      return null;
    },
    async clearDemo() {
      tasks.length = 0;
      approvals.length = 0;
      append("Demogegevens gewist", "");
    },
    async shopifyTest() {
      if (!settings.shopify_shop) throw "Vul eerst de winkelnaam in";
      return { name: "Testwinkel", currency: "EUR", domain: settings.shopify_shop };
    },
    async shopifySyncNow() {
      if (!settings.shopify_shop) throw "Vul eerst de winkelnaam in";
      shopSynced = true;
      append("Winkelgegevens gelezen (handmatig)", "Testwinkel: 2 producten");
      return syncedSummary();
    },
    async shopifySummary() {
      return shopSynced ? syncedSummary() : emptySummary();
    },
    async shopifyProducts() {
      return shopSynced ? shopProducts.map((p) => ({ ...p })) : [];
    },
    async listNotifications(limit) {
      return notifications.slice(-limit).reverse();
    },
    async sendTestNotification() {
      const results: ChannelResult[] = [];
      if (settings.whatsapp_phone && secrets.has("callmebot_api_key"))
        results.push({ channel: "WhatsApp", ok: true, message: "Verstuurd" });
      if (settings.notify_desktop) results.push({ channel: "bureaublad", ok: true, message: "Getoond" });
      if (!results.length) throw "Er is geen kanaal ingesteld: vul je WhatsApp-nummer en CallMeBot-sleutel in, of zet bureaubladmeldingen aan";
      append("Testmelding verstuurd", results.map((r) => `${r.channel}: gelukt`).join("; "));
      return results;
    },
    async financeOverview() {
      return financeOverview();
    },
    async financeSetCost(productId, costCents) {
      if (!shopSynced) throw "Onbekend product — haal eerst de winkelgegevens op";
      if (costCents !== null && costCents < 0) throw "De inkoopprijs kan niet negatief zijn";
      const title = shopProducts.find((p) => p.id === productId)?.title ?? productId;
      if (costCents === null) {
        costs.delete(productId);
        append("Inkoopprijs gewist", title);
      } else {
        costs.set(productId, costCents);
        append("Inkoopprijs ingesteld", `${title}: ${formatCents(costCents)} per stuk`);
      }
    },
    async financeLatestReport() {
      return shopSynced
        ? { day: now().slice(0, 10), text: "Gisteren: omzet €100,00 uit 1 bestelling(en). Prognose komende 30 dagen: €214,20.", created_at: now() }
        : null;
    },
    async bookkeepingMeta() {
      const quarters: string[] = [];
      const d = new Date();
      for (let i = 0; i < 4; i++) {
        quarters.push(quarterOf(d.toISOString().slice(0, 10)));
        d.setMonth(d.getMonth() - 3);
      }
      return { quarters, categories: CATEGORIES };
    },
    async bookkeepingOverview(quarter) {
      const { from, until, deadline } = quarterRange(quarter);
      const inQ = ledger.filter((t) => t.day >= from && t.day <= until && t.currency === "EUR");
      const sum = (kind: string, code: string) =>
        inQ
          .filter((t) => t.kind === kind && t.vat_code === code)
          .reduce(
            (acc, t) => ({
              base_cents: acc.base_cents + t.gross_cents - (isReverseCharge(code) ? 0 : t.vat_cents),
              vat_cents: acc.vat_cents + t.vat_cents,
            }),
            { base_cents: 0, vat_cents: 0 },
          );
      const r1a = sum("inkomst", "hoog");
      const r1b = sum("inkomst", "laag");
      const r4a = sum("uitgave", "verlegd_buiten_eu");
      const r4b = sum("uitgave", "verlegd");
      const r5b = sum("uitgave", "hoog").vat_cents + sum("uitgave", "laag").vat_cents + r4a.vat_cents + r4b.vat_cents;
      const categories = new Map<string, { kind: Transaction["kind"]; category: string; gross_cents: number; count: number }>();
      inQ.forEach((t) => {
        const key = `${t.kind}|${t.category}`;
        const c = categories.get(key) ?? { kind: t.kind, category: t.category, gross_cents: 0, count: 0 };
        c.gross_cents += t.gross_cents;
        c.count += 1;
        categories.set(key, c);
      });
      return {
        quarter,
        from,
        until,
        deadline,
        r1a,
        r1b,
        r1e: sum("inkomst", "nul"),
        foreign: sum("inkomst", "buitenland"),
        r3b: sum("inkomst", "verlegd"),
        r4a,
        r4b,
        r5b,
        payable_cents: r1a.vat_cents + r1b.vat_cents + r4a.vat_cents + r4b.vat_cents - r5b,
        categories: [...categories.values()],
        unchecked_expenses: inQ.filter((t) => t.kind === "uitgave" && t.vat_code === "geen").length,
        other_currency: 0,
        other_currency_code: null,
      };
    },
    async vatReturn(quarter) {
      const o = await this.bookkeepingOverview(quarter);
      const down = (c: number) => Math.floor(c / 100);
      const up = (c: number) => Math.ceil(c / 100);
      const box = (code: string, label: string, l: VatLine | null, withVat: boolean): VatBox => ({
        code,
        label,
        base: l ? down(l.base_cents) : 0,
        vat: withVat ? (l ? down(l.vat_cents) : 0) : null,
        base_cents: l?.base_cents ?? 0,
        vat_cents: l?.vat_cents ?? 0,
        tracked: l !== null,
      });
      const rubrieken = [
        box("1a", "Leveringen/diensten belast met hoog tarief", o.r1a, true),
        box("1b", "Leveringen/diensten belast met laag tarief", o.r1b, true),
        box("1c", "Leveringen/diensten belast met overige tarieven, behalve 0%", null, true),
        box("1d", "Privégebruik", null, true),
        box("1e", "Leveringen/diensten belast met 0% of niet bij u belast", o.r1e, false),
        box("2a", "Leveringen/diensten waarbij de btw naar u is verlegd (binnenland)", null, true),
        box("3a", "Leveringen naar landen buiten de EU (uitvoer)", null, false),
        box("3b", "Leveringen naar of diensten in landen binnen de EU", o.r3b, false),
        box("3c", "Installatie/afstandsverkopen binnen de EU", null, false),
        box("4a", "Leveringen/diensten uit landen buiten de EU", o.r4a, true),
        box("4b", "Leveringen/diensten uit landen binnen de EU", o.r4b, true),
      ];
      const r5a = rubrieken.reduce((t, r) => t + (r.vat ?? 0), 0);
      const r5b = up(o.r5b);
      const r5c = r5a - r5b;
      const snap = (rs: VatBox[], b: number) => {
        const m: Record<string, number> = {};
        rs.forEach((r) => {
          if (r.base !== null) m[`${r.code}:omzet`] = r.base;
          if (r.vat !== null) m[`${r.code}:btw`] = r.vat;
        });
        m["5b:btw"] = b;
        return m;
      };
      const f = vatFiled.get(quarter);
      const now = snap(rubrieken, r5b);
      const changes = f ? Object.entries(now).filter(([k, v]) => (f.snapshot[k] ?? 0) !== v).map(([k, v]) => ({ code: k.split(":")[0], what: k.split(":")[1], filed: f.snapshot[k] ?? 0, now: v })) : [];
      const correction = f ? r5c - f.payable : 0;
      const warnings: string[] = [];
      if (o.foreign.base_cents) warnings.push("Verkopen met een buitenlands btw-tarief horen in de OSS-aangifte (éénloketsysteem), niet in deze aangifte.");
      if (o.unchecked_expenses) warnings.push(`${o.unchecked_expenses} uitgave(n) zonder btw. Staat er op de factuur wel btw, pas het tarief dan aan: dat scheelt je geld (voorbelasting).`);
      return {
        quarter,
        from: o.from,
        until: o.until,
        deadline: o.deadline,
        ended: new Date().toISOString().slice(0, 10) > o.until,
        rubrieken,
        r5a,
        r5b,
        r5c,
        payable_cents: o.payable_cents,
        warnings,
        filed: f ? { filed_at: f.filed_at, payable: f.payable } : null,
        changes,
        correction,
        suppletie_required: Math.abs(correction) > 1000,
        icp: Object.values(
          invoices
            .filter((i) => i.issue_date && i.issue_date >= o.from && i.issue_date <= o.until && i.lines.some((l) => l.vat_code === "verlegd"))
            .reduce<Record<string, { vat_id: string; name: string; amount: number; amount_cents: number }>>((acc, i) => {
              const a = (acc[i.customer_vat_id] ??= { vat_id: i.customer_vat_id, name: i.customer_name, amount: 0, amount_cents: 0 });
              a.amount_cents += i.totals.net_cents;
              a.amount = Math.floor(a.amount_cents / 100);
              return acc;
            }, {}),
        ),
        _snapshot: now,
      } as VatReturn;
    },
    async vatReturnFiled(quarter) {
      const r = (await this.vatReturn(quarter)) as VatReturn & { _snapshot: Record<string, number> };
      if (!r.ended) throw `Het kwartaal ${quarter} is nog niet voorbij; de aangifte kan pas daarna`;
      if (vatFiled.has(quarter)) throw `De aangifte over ${quarter} staat al op ingediend`;
      vatFiled.set(quarter, { filed_at: new Date().toISOString(), payable: r.r5c, snapshot: r._snapshot });
      append("Btw-aangifte ingediend (door gebruiker)", `${quarter}: ${r.r5c >= 0 ? `te betalen €${r.r5c}` : `terug te krijgen €${-r.r5c}`}`);
      return this.vatReturn(quarter);
    },
    async vatReturnUnfile(quarter) {
      if (!vatFiled.delete(quarter)) throw "Deze aangifte staat niet op ingediend";
      append("Btw-aangifte teruggezet", quarter);
    },
    async auditfileExport(year) {
      const missing = [!settings.company_name.trim() && "bedrijfsnaam", !settings.company_vat_id.trim() && "btw-nummer"].filter(Boolean);
      if (missing.length) throw `Vul eerst je ${missing.join(" en ")} in bij Instellingen → „Facturen: bedrijfsgegevens en e-mail”; die staan verplicht in de auditfile`;
      const path = `/home/demo/Documenten/ARNET/auditfile-${year}.xaf`;
      append("Auditfile gemaakt", path);
      return path;
    },
    async bookkeepingTransactions(quarter) {
      const { from, until } = quarterRange(quarter);
      return ledger.filter((t) => t.day >= from && t.day <= until).reverse();
    },
    async bookkeepingAdd(entry) {
      if (!/^\d{4}-\d{2}-\d{2}$/.test(entry.day)) throw "Ongeldige datum";
      if (!entry.description.trim()) throw "Vul een korte omschrijving in (max. 200 tekens)";
      if (entry.gross_cents <= 0) throw "Het bedrag moet groter zijn dan 0";
      if (entry.kind === "inkomst" && entry.vat_code === "verlegd_buiten_eu") throw "Btw verlegd van buiten de EU geldt alleen voor uitgaven";
      ledger.push({
        id: ledger.length + 1,
        ...entry,
        description: entry.description.trim(),
        vat_cents: entry.kind === "inkomst" && entry.vat_code === "verlegd" ? 0 : vatFor(entry.gross_cents, entry.vat_code),
        currency: "EUR",
        source: "handmatig",
      });
      append("Boeking toegevoegd", `${entry.kind} ${entry.description}: ${formatCents(entry.gross_cents)}`);
    },
    async bookkeepingDelete(id) {
      const i = ledger.findIndex((t) => t.id === id && t.source === "handmatig");
      if (i < 0) throw "Alleen eigen boekingen kunnen verwijderd worden";
      append("Boeking verwijderd", ledger[i].description);
      ledger.splice(i, 1);
    },
    async bookkeepingSetCategory(id, category) {
      const t = ledger.find((x) => x.id === id);
      if (!t) throw "Boeking niet gevonden";
      t.category = category;
      append("Categorie gewijzigd", `${t.description} → ${category}`);
    },
    async bookkeepingExport(quarter) {
      const path = `/home/arnet/Documenten/ARNET/arnet-btw-${quarter}.csv`;
      append("Btw-overzicht geëxporteerd", path);
      return path;
    },
    async bookkeepingSuggest(description, kind) {
      const d = description.toLowerCase();
      if (kind === "inkomst") return /shopify|bestelling|webshop|order/.test(d) ? "Omzet webshop" : "Overige inkomsten";
      if (/postnl|dhl|dpd|sendcloud|verzend/.test(d)) return "Verzendkosten";
      if (/shopify|abonnement|software|hosting/.test(d)) return "Software & abonnementen";
      if (/meta|facebook|google ads|tiktok|advertentie/.test(d)) return "Advertenties";
      return "Overige kosten";
    },
    async invoicesList() {
      return [...invoices].reverse();
    },
    async invoiceCreate(inv) {
      if (!inv.customer_name.trim()) throw "Vul de naam van de klant in";
      if (!/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(inv.customer_email.trim())) throw "Ongeldig e-mailadres van de klant";
      if (!inv.lines.length) throw "Een factuur heeft 1 tot 50 regels";
      if (inv.lines.some((l) => !l.description.trim())) throw "Elke regel heeft een omschrijving nodig (max. 120 tekens)";
      if (inv.lines.some((l) => l.unit_cents <= 0)) throw "De prijs moet groter zijn dan 0";
      const vatId = checkReverseCharge(inv.lines, inv.customer_vat_id ?? "");
      const created: Invoice = {
        id: invoices.length + 1,
        number: null,
        ...inv,
        customer_vat_id: vatId,
        issue_date: null,
        due_date: null,
        status: "concept",
        sent_at: null,
        paid_at: null,
        reminders: 0,
        error: null,
        created_at: now(),
        totals: invoiceTotals(inv.lines),
      };
      invoices.push(created);
      append("Conceptfactuur gemaakt", `${inv.customer_name} — ${formatCents(created.totals.total_cents)}`);
      return created;
    },
    async invoiceDelete(id) {
      const i = invoices.findIndex((x) => x.id === id && x.status === "concept");
      if (i < 0) throw "Alleen concepten kunnen verwijderd worden; een verstuurde factuur blijft bewaard";
      append("Conceptfactuur verwijderd", invoices[i].customer_name);
      invoices.splice(i, 1);
    },
    async invoiceMarkPaid(id) {
      const inv = invoices.find((x) => x.id === id);
      if (!inv || inv.status !== "verstuurd") throw "Alleen een verstuurde factuur kan als betaald gemarkeerd worden";
      inv.status = "betaald";
      inv.paid_at = now();
      append("Factuur betaald", inv.number ?? "");
    },
    async invoiceRequestSend(id) {
      const m = missing();
      if (m.length) throw `Vul eerst bij Instellingen in: ${m.join(", ")}`;
      const inv = invoices.find((x) => x.id === id);
      if (!inv || inv.status !== "concept") throw "Deze factuur is al verstuurd of wacht op goedkeuring";
      inv.status = "wacht";
      const a: Approval = {
        id: approvals.length + 100,
        task_id: 0,
        agent_id: "facturatie",
        agent_name: "Facturatie",
        kind: "actie",
        title: `Factuur versturen aan ${inv.customer_name} (${inv.customer_email})`,
        detail: "",
        amount_cents: inv.totals.total_cents,
        platform: null,
        platform_label: null,
        status: "wacht",
        reason: null,
        created_at: now(),
        decided_at: null,
        decided_by: null,
        executed_at: null,
      };
      approvals.unshift(a);
      invoiceApprovals.set(a.id, inv.id);
      append("Goedkeuring gevraagd", a.title, "Facturatie");
      return a;
    },
    async invoiceMissingSettings() {
      return missing();
    },
    async invoicePreview(id) {
      return `/home/arnet/Documenten/ARNET/facturen/factuur-CONCEPT-${id}.pdf`;
    },
    async smtpTest() {
      if (missing().includes("e-mailserver (SMTP)")) throw "Vul eerst de e-mailserver, gebruikersnaam en het wachtwoord in";
      append("Test-e-mail verstuurd", settings.company_email);
      return `Testbericht verstuurd naar ${settings.company_email}`;
    },
    async supportList() {
      return [...support].reverse();
    },
    async supportStatus() {
      return { configured: settings.support_enabled && !!settings.imap_host && !!settings.smtp_username, last_error: null };
    },
    async supportCheckNow() {
      if (!(settings.support_enabled && settings.imap_host && settings.smtp_username))
        throw "Zet Klantenservice aan en vul de server voor inkomende e-mail in bij Instellingen";
      if (supportChecked) return 0;
      supportChecked = true;
      support.push({
        id: 1,
        from_addr: "jan@klant.nl",
        from_name: "Jan",
        subject: "Waar is mijn bestelling #1001?",
        received_at: now(),
        body: "Hoi, ik wacht al een week op mijn bestelling #1001.",
        category: "Bestelstatus",
        order_ref: "#1001",
        status: "concept",
        draft: `Beste Jan,\n\nBedankt voor je bericht. We kijken waar je pakket is.\n\nMet vriendelijke groet,\n${settings.company_name || "Het team"}`,
        draft_source: "sjabloon",
        replied_at: null,
        error: null,
      });
      append("Klantmails gelezen (handmatig)", "1 nieuw");
      return 1;
    },
    async supportSaveDraft(id, text) {
      const m = support.find((x) => x.id === id);
      if (!m || (m.status !== "concept" && m.status !== "nieuw")) throw "Dit bericht is al beantwoord of wacht op goedkeuring";
      if (!text.trim()) throw "Het antwoord is leeg of te lang";
      m.draft = text.trim();
      m.draft_source = "gebruiker";
    },
    async supportIgnore(id) {
      const m = support.find((x) => x.id === id);
      if (!m) throw "Bericht niet gevonden";
      m.status = "genegeerd";
      append("Klantmail genegeerd", `${m.from_addr} — ${m.subject}`);
    },
    async supportRequestReply(id, text) {
      if (!settings.company_email || !settings.smtp_host || !secrets.has("smtp_password"))
        throw "Vul eerst bij Instellingen je e-mailadres en de e-mailserver (SMTP) in";
      await this.supportSaveDraft(id, text);
      const m = support.find((x) => x.id === id)!;
      m.status = "wacht";
      const a: Approval = {
        id: approvals.length + 200,
        task_id: 0,
        agent_id: "klantenservice",
        agent_name: "Klantenservice",
        kind: "actie",
        title: `Antwoord sturen aan ${m.from_addr} — Re: ${m.subject}`,
        detail: m.draft.slice(0, 400),
        amount_cents: null,
        platform: null,
        platform_label: null,
        status: "wacht",
        reason: null,
        created_at: now(),
        decided_at: null,
        decided_by: null,
        executed_at: null,
      };
      approvals.unshift(a);
      supportApprovals.set(a.id, m.id);
      append("Goedkeuring gevraagd", a.title, "Klantenservice");
      return a;
    },
    async marketingOverview() {
      return marketingOverview();
    },
    async marketingSeo() {
      if (!shopSynced) return [];
      return [
        { product_id: "1", title: "Bamboe telefoonhoes", issues: ["Productnaam is kort (19 tekens); 20–70 tekens met een duidelijke omschrijving werkt beter in Google", "Beschrijving is kort (9 tekens); schrijf minstens 150 tekens over gebruik, materiaal en maten", "Geen SEO-titel ingesteld (Google gebruikt dan de productnaam)"] },
        { product_id: "2", title: "Yogamat Pro", issues: ["Productnaam is kort (11 tekens); 20–70 tekens met een duidelijke omschrijving werkt beter in Google"] },
      ];
    },
    async marketingSyncNow() {
      if (!/^(act_)?\d{5,20}$/.test(settings.meta_ad_account_id.trim())) throw "Vul eerst het Meta-advertentieaccount in bij Instellingen → Marketing";
      if (!secrets.has("meta_access_token")) throw "Sla eerst de Meta-toegangssleutel op bij Instellingen → Marketing";
      adsSynced = true;
      append("Advertentiecijfers gelezen (handmatig)", "Testadvertenties: 2 campagnes");
      return marketingOverview();
    },
    async marketingConcept(productId, kind) {
      const p = shopSynced ? shopProducts.find((x) => x.id === productId) : undefined;
      if (!p) throw "Onbekend product — haal eerst de winkelgegevens op";
      const company = settings.company_name || "onze webshop";
      const price = p.price_cents !== null ? ` Nu voor ${formatCents(p.price_cents)}.` : "";
      const stock = p.inventory !== null && p.inventory >= 1 && p.inventory <= 5 ? ` Op = op: nog maar ${p.inventory} op voorraad!` : "";
      append("Marketingconcept gemaakt", `${kind === "social" ? "Post" : "E-mail"} voor ${p.title} (sjabloon)`);
      return kind === "social"
        ? { kind, subject: null, source: "sjabloon", text: `✨ ${p.title} ✨\n\nNieuw bij ${company}.${price}${stock}\n\nBestel via de link in onze bio.\n\n#${p.title.replace(/[^\p{L}\p{N}]/gu, "")} #webshop #shoplocal` }
        : { kind, subject: `Ontdek ${p.title}`, source: "sjabloon", text: `Hoi!\n\nWe laten je graag kennismaken met ${p.title}.${price}${stock}\n\nBekijk het in onze webshop.\n\nGroet,\n${company}` };
    },
    async dropshipProducts() {
      if (!shopSynced) return [];
      return shopProducts
        .filter((p) => p.status === "ACTIVE")
        .map((p): ProductCheck => {
          const supplier = suppliers.get(p.id) ?? null;
          const cost = costs.get(p.id) ?? null;
          const issues: string[] = [];
          if (!supplier) issues.push("Geen leverancier ingevuld");
          if (cost === null) issues.push("Geen inkoopprijs ingevuld");
          let margin: number | null = null;
          let pct: number | null = null;
          if (p.price_cents !== null && cost !== null) {
            const exVat = Math.round((p.price_cents * 100) / 121);
            margin = exVat - cost - (supplier?.shipping_cents ?? 0);
            pct = Math.round((margin * 100) / exVat);
            if (margin < 0) issues.push(`Verlies van €${(-margin / 100).toFixed(2).replace(".", ",")} per stuk — verhoog de prijs of zoek een goedkopere leverancier`);
            else if (pct < settings.dropship_min_margin_pct) issues.push(`Lage marge: ${pct}% (minder dan ${settings.dropship_min_margin_pct}%)`);
          }
          if (supplier?.lead_days && supplier.lead_days > settings.promised_delivery_days)
            issues.push(`Levertijd ${supplier.lead_days} dagen is langer dan de ${settings.promised_delivery_days} dagen die je klanten belooft — pas je winkeltekst aan of kies een snellere leverancier`);
          return { product_id: p.id, title: p.title, price_cents: p.price_cents, cost_cents: cost, supplier, ad_cost_cents: null, margin_cents: margin, margin_pct: pct, issues };
        });
    },
    async dropshipOrders() {
      const orders = dropshipOrders();
      const lists: PurchaseList[] = [];
      for (const o of orders.filter((x) => !x.ordered_at))
        for (const l of o.lines) {
          let list = lists.find((x) => x.supplier === l.supplier);
          if (!list) lists.push((list = { supplier: l.supplier, lines: [], total_cents: 0 }));
          list.total_cents += (l.cost_cents ?? 0) * l.quantity;
          list.lines.push({ title: l.title, sku: l.sku, quantity: l.quantity, url: l.url, cost_cents: l.cost_cents, orders: [o.name] });
        }
      return { orders, purchase_lists: lists };
    },
    async dropshipSetSupplier(productId, supplier) {
      const p = shopSynced ? shopProducts.find((x) => x.id === productId) : undefined;
      if (!p) throw "Onbekend product — haal eerst de winkelgegevens op";
      if (!supplier) {
        suppliers.delete(productId);
        append("Leverancier gewist", p.title);
        return;
      }
      const name = supplier.supplier.trim();
      if (!name) throw "Vul de naam van de leverancier in (hooguit 80 tekens)";
      if (supplier.url && !/^https?:\/\/\S+$/.test(supplier.url.trim())) throw "De link moet beginnen met https:// (of laat hem leeg)";
      if (supplier.lead_days !== null && (supplier.lead_days < 1 || supplier.lead_days > 90)) throw "Levertijd moet tussen 1 en 90 dagen liggen";
      suppliers.set(productId, { ...supplier, supplier: name, url: supplier.url.trim() });
      append("Leverancier ingesteld", `${p.title}: ${name}, verzending €${(supplier.shipping_cents / 100).toFixed(2).replace(".", ",")}${supplier.lead_days ? `, levertijd ${supplier.lead_days} dagen` : ""}`);
    },
    async dropshipMarkOrdered(orderId, ordered, note) {
      if (!shopSynced || orderId !== "1004") throw "Onbekende bestelling — haal eerst de winkelgegevens op";
      if (ordered) {
        orderedAt.set(orderId, { at: now(), note: note.trim() });
        append("Besteld bij leverancier", `#1004${note.trim() ? ` (${note.trim()})` : ""}`);
      } else {
        orderedAt.delete(orderId);
        append("Bestelling bij leverancier teruggezet", "#1004");
      }
    },
    async videoStatus() {
      return { ffmpeg: true, folder: VIDEO_DIR };
    },
    async videoList() {
      return [...videos];
    },
    async videoPickFile() {
      return "/home/gebruiker/Video's/Mijn opname.mp4";
    },
    async videoProduct(productId) {
      const p = shopSynced ? shopProducts.find((x) => x.id === productId) : undefined;
      if (!p) throw "Onbekend product — haal eerst de winkelgegevens op";
      const v = addVideo(`${p.title.toLowerCase().replace(/[^a-z0-9]+/g, "-")}.mp4`);
      append("Productvideo gemaakt", `${p.title}: 2 foto's, 8 seconden → ${v.path}`, "Video-editing");
      const company = settings.company_name || "onze webshop";
      return { path: v.path, seconds: 7.5, detail: "2 foto's", caption: `✨ ${p.title} ✨\n\nNieuw bij ${company}.\n\n#${p.title.replace(/\s/g, "")} #webshop #shoplocal` };
    },
    async videoRemoveSilences(path) {
      if (!/\.(mp4|mov|mkv|webm|avi|m4v)$/i.test(path)) throw "Kies een videobestand (mp4, mov, mkv, webm, avi, m4v)";
      const v = addVideo("mijn-opname-zonder-stiltes.mp4");
      append("Stiltes weggeknipt", `12 van 95 seconden stilte weggeknipt → ${v.path}`, "Video-editing");
      return { path: v.path, seconds: 83, detail: "12,0 seconden stilte weggeknipt", caption: null };
    },
    async videoShorts(path) {
      if (!/\.(mp4|mov|mkv|webm|avi|m4v)$/i.test(path)) throw "Kies een videobestand (mp4, mov, mkv, webm, avi, m4v)";
      const parts = [addVideo("mijn-opname-01.mp4"), addVideo("mijn-opname-02.mp4")];
      append("Shorts gemaakt", `2 staande stukken van hooguit 60 seconden → ${VIDEO_DIR}/mijn-opname-shorts`, "Video-editing");
      return parts.map((v, i) => ({ path: v.path, seconds: i === 0 ? 60 : 35, detail: "", caption: null }));
    },
    async videoOpen() {},
    async backupCreate(password) {
      if (password.length < 10) throw "Kies een wachtwoord van minstens 10 tekens";
      const path = `/home/gebruiker/arnet-backup-${now().slice(0, 10)}.arnetbak`;
      append("Back-up gemaakt", `${path} (versleuteld, zonder API-sleutels)`);
      return { path, size_bytes: 48_211, created_at: now() };
    },
    async backupRestore(password) {
      if (!stop.active) throw "Zet eerst de noodstop aan, zodat geen agent iets doet tijdens het terugzetten";
      if (password.length < 10) throw "Verkeerd wachtwoord, of het bestand is beschadigd";
      append("Back-up teruggezet", "arnet-backup.arnetbak. Vul je API-sleutels opnieuw in bij Instellingen.");
      return now();
    },
    async openLink(url) {
      if (!/^https?:\/\/\S+$/.test(url)) throw "Alleen webadressen (https://…) kunnen geopend worden";
    },
    async subtitlesStatus() {
      return {
        models: [
          { id: "base" as const, label: "Basis (148 MB, snel)", size: 147_951_465, installed: installedModels.has("base"), downloading: null },
          { id: "small" as const, label: "Nauwkeurig (488 MB, beter Nederlands, ongeveer 3× zo traag)", size: 487_601_967, installed: installedModels.has("small"), downloading: null },
        ],
        chosen: settings.subtitle_model,
        program: true,
      };
    },
    async subtitlesDownload(model) {
      installedModels.add(model);
      append("Taalmodel ondertitels geïnstalleerd", `${model} (controlesom klopt)`, "Video-editing");
    },
    async subtitlesMake(path, burn) {
      if (!installedModels.has(settings.subtitle_model)) throw "Download eerst het taalmodel voor ondertitels (eenmalig)";
      if (!/\.(mp4|mov|mkv|webm|avi|m4v)$/i.test(path)) throw "Kies een videobestand (mp4, mov, mkv, webm, avi, m4v)";
      const video = burn ? addVideo("mijn-opname-ondertiteld.mp4") : null;
      append("Ondertitels gemaakt", `3 ondertitels → ${VIDEO_DIR}/mijn-opname.srt`, "Video-editing");
      return {
        srt_path: `${VIDEO_DIR}/mijn-opname.srt`,
        video: video ? { path: video.path, seconds: 12, detail: "3 ondertitels in beeld", caption: null } : null,
        text: "Welkom bij onze webshop. Vandaag laten we de nieuwe telefoonhoes zien. Bestel hem nu.",
        cues: 3,
      };
    },
    async bankImport(data) {
      // Demo: alleen de CSV van ING (de echte app leest ook CAMT.053 en Rabobank)
      const text = new TextDecoder().decode(Uint8Array.from(atob(data), (c) => c.charCodeAt(0)));
      const rows = text.split(/\r?\n/).filter((l) => l.trim()).map((l) => l.split(";").map((f) => f.replace(/^"|"$/g, "")));
      if (!rows.length || !rows[0].includes("Af Bij")) throw "Onbekend formaat. Download het afschrift als CAMT.053 (XML), of als CSV van ING of Rabobank";
      const h = rows[0];
      const c = (n: string) => h.indexOf(n);
      let added = 0;
      for (const r of rows.slice(1)) {
        const day = `${r[c("Datum")].slice(0, 4)}-${r[c("Datum")].slice(4, 6)}-${r[c("Datum")].slice(6, 8)}`;
        const cents = Math.round(Number(r[c("Bedrag (EUR)")].replace(/\./g, "").replace(",", ".")) * 100) * (r[c("Af Bij")] === "Af" ? -1 : 1);
        const key = r.join("|");
        if (bankTxs.some((t) => t.key === key)) continue;
        bankTxs.push({ key, id: bankTxs.length + 1, account: r[c("Rekening")], day, amount_cents: cents, counterparty: r[c("Naam / Omschrijving")], counterparty_iban: r[c("Tegenrekening")], description: r[c("Mededelingen")] ?? "", reference: "", source: "ing-csv", invoice_id: null, invoice_number: null, purchase_id: null, purchase_label: null, booked: false });
        added++;
      }
      const matched: [string, number][] = [];
      for (const t of bankTxs.filter((x) => x.amount_cents > 0 && x.invoice_id === null)) {
        const hits = invoices.filter((i) => i.status === "verstuurd" && i.totals.total_cents === t.amount_cents && i.number && normNum(t.description).includes(normNum(i.number)));
        if (hits.length === 1) {
          await this.invoiceMarkPaid(hits[0].id);
          t.invoice_id = hits[0].id;
          matched.push([hits[0].number!, t.amount_cents]);
        }
      }
      for (const t of bankTxs.map(bankView).filter((x) => x.amount_cents < 0 && !bankDone(x))) {
        const hits = openPurchases().filter((p) => p.total_cents === -t.amount_cents && normNum(t.description).includes(normNum(p.number)));
        if (hits.length === 1) {
          await this.bankLinkPurchase(t.id, hits[0].id);
          matched.push([`${hits[0].supplier} ${hits[0].number}`, t.amount_cents]);
        }
      }
      append("Bankafschrift ingelezen", `ing-csv: ${rows.length - 1} transacties, ${added} nieuw, ${matched.length} factuur/facturen gekoppeld`);
      return { format: "ing-csv", read: rows.length - 1, new: added, duplicates: rows.length - 1 - added, matched };
    },
    async bankList(all) {
      const v = [...bankTxs].sort((a, b) => b.day.localeCompare(a.day) || b.id - a.id).map(bankView);
      return all ? v : v.filter((t) => !bankDone(t));
    },
    async bankSummary() {
      const open = bankTxs.map(bankView).filter((t) => !bankDone(t));
      return {
        accounts: Array.from(new Set(bankTxs.map((t) => t.account))).map((iban) => ({ iban, balance_cents: null, balance_day: null })),
        open_in: open.filter((t) => t.amount_cents > 0).length,
        open_out: open.filter((t) => t.amount_cents < 0).length,
        last_day: bankTxs.length ? bankTxs.map((t) => t.day).sort().slice(-1)[0] : null,
      };
    },
    async bankSuggestions(id) {
      const t = bankTxs.find((x) => x.id === id);
      if (!t || t.amount_cents <= 0) return [];
      return invoices.filter((i) => i.status === "verstuurd" && i.totals.total_cents === t.amount_cents);
    },
    async bankLink(id, invoiceId) {
      const t = bankTxs.find((x) => x.id === id);
      const inv = invoices.find((i) => i.id === invoiceId);
      if (!t || !inv) throw "Niet gevonden";
      if (t.amount_cents !== inv.totals.total_cents) throw "Het bedrag is niet gelijk aan de factuur. Deelbetalingen koppelt ARNET nog niet";
      await this.invoiceMarkPaid(invoiceId);
      t.invoice_id = invoiceId;
      append("Betaling gekoppeld", `${t.day} → factuur ${inv.number}`);
    },
    async bankUnlink(id) {
      const t = bankTxs.find((x) => x.id === id);
      if (t && t.purchase_id !== null) {
        await this.purchaseUnpaid(t.purchase_id);
        return;
      }
      if (!t || t.invoice_id === null) throw "Deze transactie is niet gekoppeld";
      const inv = invoices.find((i) => i.id === t.invoice_id);
      if (inv && inv.status === "betaald") inv.status = "verstuurd";
      t.invoice_id = null;
    },
    async bankBook(id, vatCode, category, description) {
      const t = bankTxs.find((x) => x.id === id);
      if (!t) throw "Banktransactie niet gevonden";
      if (bankBooked.has(id)) throw "Deze transactie is al geboekt";
      if (bankDone(bankView(t))) throw "Deze betaling hoort bij een factuur; die is al geboekt";
      bankBooked.add(id);
      append("Boeking toegevoegd", `${t.amount_cents > 0 ? "inkomst" : "uitgave"} ${description || t.counterparty} (${vatCode}, ${category})`);
    },
    async bankBookAccount(id, account, description) {
      const t = bankTxs.find((x) => x.id === id);
      if (!t) throw "Banktransactie niet gevonden";
      if (bankDone(bankView(t))) throw "Deze transactie is al verwerkt";
      if (account === "1100") throw "Kies een andere rekening dan Bank";
      const amount = Math.abs(t.amount_cents);
      const bank = { account: "1100", debit_cents: t.amount_cents > 0 ? amount : 0, credit_cents: t.amount_cents > 0 ? 0 : amount };
      const other = { account, debit_cents: bank.credit_cents, credit_cents: bank.debit_cents };
      journals.push({ journal_id: journals.length + 1, day: t.day, description: description || `${t.counterparty} ${t.description}`.trim(), source: "bank", lines: [bank, other] });
      bankBooked.add(id);
    },
    async bankPurchaseSuggestions(id) {
      const t = bankTxs.find((x) => x.id === id);
      if (!t || t.amount_cents >= 0 || bankDone(bankView(t))) return [];
      const score = (p: Purchase) => (normNum(t.description).includes(normNum(p.number)) ? 10 : 0) + (p.supplier_iban && p.supplier_iban === t.counterparty_iban ? 6 : 0);
      return openPurchases()
        .filter((p) => p.total_cents === -t.amount_cents)
        .sort((a, b) => score(b) - score(a));
    },
    async bankLinkPurchase(id, purchaseId) {
      const t = bankTxs.find((x) => x.id === id);
      const p = purchases.find((x) => x.id === purchaseId);
      if (!t || !p) throw "Niet gevonden";
      if (bankDone(bankView(t))) throw "Deze transactie is al gekoppeld of geboekt";
      if (t.amount_cents >= 0) throw "Alleen een afschrijving kan bij een inkoopfactuur horen";
      if (p.paid_at) throw "Deze inkoopfactuur is al betaald";
      if (purchaseView(p).total_cents !== -t.amount_cents) throw "Het bedrag is niet gelijk aan de inkoopfactuur. Deelbetalingen koppelt ARNET nog niet";
      p.paid_at = `${t.day}T12:00:00Z`;
      t.purchase_id = purchaseId;
      append("Betaling gekoppeld", `${t.day} → inkoopfactuur ${p.number}`);
    },
    async purchasesList(openOnly) {
      return purchases
        .filter((p) => !openOnly || !p.paid_at)
        .map(purchaseView)
        .sort((a, b) => a.due_date.localeCompare(b.due_date) || a.id - b.id);
    },
    async purchasesSummary() {
      const open = openPurchases();
      const today = new Date().toISOString().slice(0, 10);
      const soon = plusDays(today, 7);
      const sum = (l: Purchase[]) => l.reduce((s, p) => s + p.total_cents, 0);
      const aging: [number, number, number, number] = [0, 0, 0, 0];
      for (const p of open) {
        const age = Math.round((Date.parse(`${today}T12:00:00`) - Date.parse(`${p.invoice_date}T12:00:00`)) / 86_400_000);
        aging[age <= 30 ? 0 : age <= 60 ? 1 : age <= 90 ? 2 : 3] += p.total_cents;
      }
      const overdue = open.filter((p) => p.due_date < today);
      const dueSoon = open.filter((p) => p.due_date >= today && p.due_date <= soon);
      return { open_count: open.length, open_cents: sum(open), overdue_count: overdue.length, overdue_cents: sum(overdue), due_soon_count: dueSoon.length, due_soon_cents: sum(dueSoon), aging_cents: aging };
    },
    async purchaseCreate(np) {
      const rel = relations.find((r) => r.id === np.relation_id);
      if (!rel) throw "Relatie niet gevonden";
      if (rel.archived) throw "Deze leverancier is gearchiveerd";
      if (rel.kind === "klant") throw `'${rel.name}' staat als klant, niet als leverancier. Pas dat aan bij Relaties`;
      const number = np.number.trim();
      if (!number) throw "Vul het factuurnummer van de leverancier in";
      if (!/^\d{4}-\d{2}-\d{2}$/.test(np.invoice_date)) throw `Ongeldige datum '${np.invoice_date}'`;
      const due = np.due_date?.trim() ? np.due_date : plusDays(np.invoice_date, rel.payment_days);
      if (due < np.invoice_date) throw "De vervaldatum ligt vóór de factuurdatum";
      if (!np.lines.length || np.lines.length > 30) throw "Een inkoopfactuur heeft 1 tot 30 regels";
      const lines = np.lines.map((l) => {
        if (!COST_CATEGORIES.includes(l.category)) throw `Onbekende kostencategorie '${l.category}'`;
        if (!(l.net_cents > 0)) throw "Elk bedrag moet groter zijn dan 0";
        const vat = l.vat_cents ?? vatOn(l.net_cents, l.vat_code);
        if (vat < 0 || ((l.vat_code === "nul" || l.vat_code === "geen") && vat !== 0)) throw "Het btw-bedrag past niet bij het tarief";
        if (Math.abs(vat - vatOn(l.net_cents, l.vat_code)) > 2 + Math.floor(l.net_cents / 10_000)) throw `Het btw-bedrag (${formatCents(vat)}) klopt niet bij ${l.vat_code} over ${formatCents(l.net_cents)}`;
        return { description: l.description.trim() || l.category, category: l.category, net_cents: l.net_cents, vat_code: l.vat_code, vat_cents: vat };
      });
      if (np.attachment && !atob(np.attachment).startsWith("%PDF")) throw "Dit bestand is geen PDF";
      if (purchases.some((p) => p.relation_id === rel.id && p.number === number)) throw `Factuur ${number} van ${rel.name} staat er al in`;
      const id = Math.max(0, ...purchases.map((p) => p.id)) + 1;
      const stored: StoredPurchase = { id, relation_id: rel.id, number, invoice_date: np.invoice_date, due_date: due!, description: np.description.trim(), has_attachment: !!np.attachment, paid_at: null, lines };
      purchases.push(stored);
      lines.forEach((l, n) =>
        ledger.push({
          id: ledger.length + 1,
          day: np.invoice_date,
          kind: "uitgave",
          category: l.category,
          description: `Inkoopfactuur ${number} — ${rel.name}: ${l.description}`,
          gross_cents: isReverseCharge(l.vat_code) ? l.net_cents : l.net_cents + l.vat_cents,
          vat_cents: l.vat_cents,
          vat_code: l.vat_code,
          currency: "EUR",
          source: "inkoop",
          purchase_ref: `inkoop:${id}:${n}`,
        } as Transaction),
      );
      const view = purchaseView(stored);
      append("Inkoopfactuur geboekt", `${rel.name} ${number} — ${formatCents(view.total_cents)}`);
      return view;
    },
    async purchaseDelete(id) {
      const p = purchases.find((x) => x.id === id);
      if (!p) throw "Inkoopfactuur niet gevonden";
      if (p.paid_at) throw "Een betaalde inkoopfactuur kan niet verwijderd worden";
      purchases = purchases.filter((x) => x.id !== id);
      for (let i = ledger.length - 1; i >= 0; i--) if ((ledger[i] as Transaction & { purchase_ref?: string }).purchase_ref?.startsWith(`inkoop:${id}:`)) ledger.splice(i, 1);
      append("Inkoopfactuur verwijderd", p.number);
    },
    async purchasePaid(id, day) {
      const p = purchases.find((x) => x.id === id);
      if (!p) throw "Inkoopfactuur niet gevonden";
      if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) throw `Ongeldige datum '${day}'`;
      if (p.paid_at) throw "Deze inkoopfactuur is al betaald";
      p.paid_at = `${day}T12:00:00Z`;
      append("Inkoopfactuur betaald", p.number);
    },
    async purchaseUnpaid(id) {
      const p = purchases.find((x) => x.id === id);
      if (!p) throw "Inkoopfactuur niet gevonden";
      p.paid_at = null;
      for (const t of bankTxs) if (t.purchase_id === id) t.purchase_id = null;
      append("Inkoopfactuur weer open", p.number);
    },
    async purchaseReadPdf(data) {
      if (!atob(data).startsWith("%PDF")) throw "Dit bestand is geen PDF";
      // Demo: geen pdftotext in de browser; de echte app leest de tekst uit de PDF
      const sup = relations.find((r) => r.kind !== "klant" && !r.archived);
      return { number: "F-2026-118", invoice_date: new Date().toISOString().slice(0, 10), due_date: null, total_cents: 12_100, vat_cents: 2_100, iban: sup?.iban || null, relation_id: sup?.id ?? null };
    },
    async purchaseOpenAttachment(id) {
      if (!purchases.find((x) => x.id === id)?.has_attachment) throw "Bij deze factuur is geen PDF bewaard";
    },
    async ledgerAccounts() {
      return GL_ACCOUNTS.map((a) => [...a] as [string, string, AccountKind]);
    },
    async ledgerProfitLoss(from, until) {
      const t = glTotals(from, until);
      const revenue = t.filter((a) => a.kind === "opbrengst" && a.balance_cents !== 0);
      const costs = t.filter((a) => a.kind === "kosten" && a.balance_cents !== 0);
      const revenue_cents = revenue.reduce((s, a) => s + a.balance_cents, 0);
      const costs_cents = costs.reduce((s, a) => s + a.balance_cents, 0);
      return { from, until, revenue, costs, revenue_cents, costs_cents, result_cents: revenue_cents - costs_cents };
    },
    async ledgerBalance(at) {
      const t = glTotals("", at);
      const activa = t.filter((a) => a.kind === "activa" && a.balance_cents !== 0);
      const passiva = t.filter((a) => a.kind === "passiva" && a.balance_cents !== 0);
      const sum = (k: AccountKind) => t.filter((a) => a.kind === k).reduce((s, a) => s + a.balance_cents, 0);
      const result_cents = sum("opbrengst") - sum("kosten");
      return { at, activa, passiva, result_cents, activa_cents: sum("activa"), passiva_cents: sum("passiva") + result_cents };
    },
    async ledgerCard(account, from, until) {
      const kind = glKind(account);
      let opening = 0;
      const lines: LedgerCard["lines"] = [];
      for (const e of glEntries(until))
        for (const l of e.lines.filter((x) => x.account === account)) {
          const delta = natural(kind, l.debit_cents, l.credit_cents);
          if (e.day < from) opening += delta;
          else lines.push({ day: e.day, description: e.description, source: e.source, debit_cents: l.debit_cents, credit_cents: l.credit_cents, balance_cents: (lines.length ? lines[lines.length - 1].balance_cents : opening) + delta });
        }
      return { account, name: glName(account), opening_cents: opening, lines, closing_cents: lines.length ? lines[lines.length - 1].balance_cents : opening };
    },
    async ledgerJournals() {
      return [...journals].reverse().map((j) => ({ ...j, lines: j.lines.map((l) => ({ ...l })) }));
    },
    async ledgerAddJournal(j, opening) {
      if (!/^\d{4}-\d{2}-\d{2}$/.test(j.day)) throw "Ongeldige datum";
      if (!j.description.trim()) throw "Vul een omschrijving in (max. 200 tekens)";
      if (j.lines.length < 2) throw "Een boeking heeft 2 tot 30 regels";
      if (j.lines.some((l) => !GL_ACCOUNTS.some((a) => a[0] === l.account))) throw "Onbekende grootboekrekening";
      if (j.lines.some((l) => l.debit_cents < 0 || l.credit_cents < 0 || (l.debit_cents > 0) === (l.credit_cents > 0))) throw "Elke regel heeft óf een debet- óf een creditbedrag (groter dan 0)";
      const d = j.lines.reduce((s, l) => s + l.debit_cents, 0);
      const c = j.lines.reduce((s, l) => s + l.credit_cents, 0);
      if (d !== c) throw `Debet (${formatCents(d)}) en credit (${formatCents(c)}) zijn niet gelijk`;
      const id = journals.length + 1;
      journals.push({ journal_id: id, day: j.day, description: j.description.trim(), source: opening ? "beginbalans" : "memoriaal", lines: j.lines.map((l) => ({ ...l })) });
      append("Memoriaalboeking", `${j.day} ${j.description.trim()} — ${formatCents(d)}`);
      return id;
    },
    async ledgerDeleteJournal(id) {
      journals = journals.filter((j) => j.journal_id !== id);
    },
    async ledgerBankCheck() {
      return { statement_cents: null, statement_day: null, ledger_cents: (await this.ledgerCard("1100", "", "9999-12-31")).closing_cents, difference_cents: null };
    },
    async relationsList(includeArchived) {
      return relations
        .filter((r) => includeArchived || !r.archived)
        .sort((a, b) => a.name.localeCompare(b.name, "nl"))
        .map((r) => ({ ...r }));
    },
    async relationCreate(r) {
      const clean = relationCheck(r, 0);
      const rel = { ...clean, id: relations.length + 1, archived: false };
      relations.push(rel);
      append("Relatie toegevoegd", `${rel.name} (${rel.kind})`);
      return { ...rel };
    },
    async relationUpdate(id, r) {
      const i = relations.findIndex((x) => x.id === id);
      if (i < 0) throw "Relatie niet gevonden";
      relations[i] = { ...relationCheck(r, id), id, archived: relations[i].archived };
      append("Relatie gewijzigd", relations[i].name);
      return { ...relations[i] };
    },
    async relationArchive(id, archived) {
      const r = relations.find((x) => x.id === id);
      if (!r) throw "Relatie niet gevonden";
      r.archived = archived;
      append(archived ? "Relatie gearchiveerd" : "Relatie teruggehaald", r.name);
    },
    async relationsImport() {
      let added = 0;
      for (const inv of [...invoices].reverse()) {
        if (relations.some((r) => r.name.toLowerCase() === inv.customer_name.toLowerCase())) continue;
        await this.relationCreate({ kind: "klant", name: inv.customer_name, contact: "", email: inv.customer_email, phone: "", address: inv.customer_address, kvk: "", vat_id: "", iban: "", payment_days: 14, notes: "" });
        added++;
      }
      return added;
    },
    async quotesList() {
      return [...quotes].reverse().map(quoteView);
    },
    async quoteCreate(q) {
      quoteCheck(q);
      const today = new Date().toISOString().slice(0, 10);
      const prefix = `OF-${today.slice(0, 4)}-`;
      const n = quotes.filter((x) => x.number.startsWith(prefix)).length + 1;
      const saved = { id: quotes.length + 1, number: `${prefix}${String(n).padStart(4, "0")}`, relation_id: q.relation_id, title: q.title.trim(), intro: q.intro.trim(), created_on: today, created_at: now(), valid_until: plusDays(today, q.valid_days), status: "concept" as QuoteStatus, invoice_id: null, lines: q.lines.map((l) => ({ ...l })) };
      quotes.push(saved);
      const view = quoteView(saved);
      append("Offerte gemaakt", `${view.number} — ${view.relation_name} — ${formatCents(view.totals.total_cents)}`);
      return view;
    },
    async quoteUpdate(id, q) {
      const old = quotes.find((x) => x.id === id);
      if (!old) throw "Offerte niet gevonden";
      if (old.status !== "concept") throw "Alleen een concept kan aangepast worden";
      quoteCheck(q);
      Object.assign(old, { relation_id: q.relation_id, title: q.title.trim(), intro: q.intro.trim(), valid_until: plusDays(old.created_on, q.valid_days), lines: q.lines.map((l) => ({ ...l })) });
      return quoteView(old);
    },
    async quoteDelete(id) {
      const q = quotes.find((x) => x.id === id);
      if (!q || q.status !== "concept") throw "Alleen een concept kan verwijderd worden; een verstuurde offerte blijft bewaard";
      quotes = quotes.filter((x) => x.id !== id);
      append("Offerte verwijderd", q.number);
    },
    async quoteStatus(id, status) {
      const q = quotes.find((x) => x.id === id);
      if (!q) throw "Offerte niet gevonden";
      const cur = quoteView(q).status;
      const ok =
        (cur === "concept" && status === "verstuurd") ||
        ((cur === "concept" || cur === "verstuurd") && (status === "geaccepteerd" || status === "afgewezen")) ||
        ((cur === "geaccepteerd" || cur === "afgewezen") && status === "verstuurd");
      if (!ok) throw `Een offerte met status '${cur}' kan niet naar '${status}'`;
      q.status = status;
      append(`Offerte ${status}`, `${q.number} — ${quoteView(q).relation_name}`);
      return quoteView(q);
    },
    async quoteInvoice(id) {
      const q = quotes.find((x) => x.id === id);
      if (!q) throw "Offerte niet gevonden";
      const view = quoteView(q);
      if (view.status !== "geaccepteerd") throw "Zet de offerte eerst op 'geaccepteerd'";
      const rel = relations.find((r) => r.id === q.relation_id)!;
      if (!/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(rel.email)) throw `Vul eerst het e-mailadres van '${rel.name}' in bij Relaties`;
      const inv = await this.invoiceCreate({ customer_name: rel.name, customer_email: rel.email, customer_address: rel.address, notes: `Volgens offerte ${q.number} (${q.title})`, lines: q.lines.map((l) => ({ ...l })), customer_vat_id: rel.vat_id });
      q.status = "gefactureerd";
      q.invoice_id = inv.id;
      return inv;
    },
    async quotePdf(id) {
      const q = quotes.find((x) => x.id === id);
      if (!q) throw "Offerte niet gevonden";
      return `/home/demo/Documenten/ARNET/offertes/offerte-${q.number}.pdf`;
    },
    async hoursList(fromDay) {
      return entriesNow()
        .filter((e) => e.day >= fromDay)
        .sort((a, b) => b.day.localeCompare(a.day) || b.id - a.id);
    },
    async hoursAdd(entry) {
      return addEntry(entry);
    },
    async hoursDelete(id) {
      const e = entriesNow().find((x) => x.id === id);
      if (!e) throw "Registratie niet gevonden";
      if (e.invoice_id !== null) throw "Deze uren staan al op een factuur. Verwijder eerst de conceptfactuur";
      timeEntries = timeEntries.filter((x) => x.id !== id);
    },
    async hoursSummary() {
      const week_start = mondayOf(new Date());
      const all = entriesNow();
      const week = all.filter((e) => e.day >= week_start);
      const unbilled: HoursSummary["unbilled"] = [];
      for (const e of all.filter((x) => x.rate_cents > 0 && x.invoice_id === null)) {
        const u = unbilled.find((x) => x.client === e.client);
        if (u) {
          u.minutes += e.minutes;
          u.amount_cents += hoursAmount(e.minutes, e.rate_cents);
        } else unbilled.push({ client: e.client, minutes: e.minutes, amount_cents: hoursAmount(e.minutes, e.rate_cents) });
      }
      return {
        week_start,
        week_minutes: week.reduce((t, e) => t + e.minutes, 0),
        week_billable_minutes: week.filter((e) => e.rate_cents > 0).reduce((t, e) => t + e.minutes, 0),
        unbilled,
        unbilled_cents: unbilled.reduce((t, u) => t + u.amount_cents, 0),
        timer: timer ? { ...timer } : null,
      };
    },
    async hoursTimerStart(t) {
      if (timer) throw "Er loopt al een timer. Stop die eerst";
      if (!t.client.trim()) throw "Vul de klant in";
      timer = { ...t, client: t.client.trim(), started_at: now() };
      return { ...timer };
    },
    async hoursTimerStop() {
      if (!timer) throw "Er loopt geen timer";
      const minutes = Math.min(1440, Math.max(1, Math.ceil((Date.now() - Date.parse(timer.started_at)) / 60000)));
      const { started_at, ...rest } = timer;
      const e = addEntry({ ...rest, day: started_at.slice(0, 10), minutes });
      timer = null;
      return e;
    },
    async hoursTimerCancel() {
      timer = null;
    },
    async hoursInvoice(req) {
      const open = entriesNow().filter((e) => e.client === req.client.trim() && e.rate_cents > 0 && e.invoice_id === null);
      if (!open.length) throw `Er zijn geen openstaande declarabele uren voor '${req.client.trim()}'`;
      const groups: { project: string; rate: number; minutes: number }[] = [];
      for (const e of open.sort((a, b) => a.day.localeCompare(b.day) || a.id - b.id)) {
        const project = e.project || "Werkzaamheden";
        const g = groups.find((x) => x.project === project && x.rate === e.rate_cents);
        if (g) g.minutes += e.minutes;
        else groups.push({ project, rate: e.rate_cents, minutes: e.minutes });
      }
      const first = open[0].day;
      const last = open[open.length - 1].day;
      const inv = await this.invoiceCreate({
        customer_name: req.client.trim(),
        customer_email: req.customer_email,
        customer_address: req.customer_address,
        notes: first === last ? `Uren van ${first}` : `Uren van ${first} t/m ${last}`,
        lines: groups.map((g) => ({
          description: `${g.project}: ${formatMinutes(g.minutes)} uur à ${formatCents(g.rate).replace("€ ", "€")}`,
          quantity: 1,
          unit_cents: hoursAmount(g.minutes, g.rate),
          vat_code: req.vat_code,
        })),
      });
      for (const e of timeEntries) if (open.some((o) => o.id === e.id)) e.invoice_id = inv.id;
      return inv;
    },
    async utmCreate(link) {
      const url = buildUtm(link);
      const clean = (v: string) => utmValue(v);
      const saved = { id: ++utmId, url, base: link.base.trim(), source: clean(link.source), medium: clean(link.medium), campaign: clean(link.campaign), created_at: now() };
      utmLinks.unshift(saved);
      return { ...saved };
    },
    async utmRecent() {
      return utmLinks.map((l) => ({ ...l }));
    },
    async utmDelete(id) {
      utmLinks = utmLinks.filter((l) => l.id !== id);
    },
    async devOverview() {
      return {
        tools: [
          { id: "git", name: "Git", version: "2.47.3" },
          { id: "codium", name: "VSCodium", version: "1.140.06880" },
          { id: "podman", name: "Podman", version: "5.4.2" },
          { id: "node", name: "Node.js", version: "20.19.2" },
          { id: "python", name: "Python", version: "3.13.5" },
          { id: "rust", name: "Rust", version: "1.85.0" },
          { id: "go", name: "Go", version: "1.24.4" },
          { id: "java", name: "Java", version: "21.0.8" },
          { id: "psql", name: "PostgreSQL", version: "17.6" },
        ],
        projects_dir: "/home/demo/Projecten",
        projects: [
          { name: "klantportaal", path: "/home/demo/Projecten/klantportaal", branch: "main", changes: 3 },
          { name: "bakkerij-app", path: "/home/demo/Projecten/bakkerij-app", branch: "feature/bestellen", changes: 0 },
          { name: "notities", path: "/home/demo/Projecten/notities", branch: null, changes: null },
        ],
        databases: [
          { id: "postgresql", name: "PostgreSQL", installed: true, active: false, port: 5432, start: "sudo systemctl start postgresql" },
          { id: "mariadb", name: "MariaDB (MySQL)", installed: true, active: false, port: 3306, start: "sudo systemctl start mariadb" },
          { id: "redis", name: "Redis", installed: true, active: false, port: 6379, start: "sudo systemctl start redis-server" },
        ],
      };
    },
    async devOpenProject(path) {
      if (!path.startsWith("/home/demo/Projecten/")) throw "Alleen projecten uit je map Projecten kunnen geopend worden.";
    },
    async studioOverview() {
      const day = (n: number) => new Date(Date.now() - n * 3_600_000).toISOString();
      return {
        tools: [
          { id: "gimp", name: "GIMP", version: "3.0.4" },
          { id: "inkscape", name: "Inkscape", version: "1.4" },
          { id: "krita", name: "Krita", version: "5.2.9" },
          { id: "scribus", name: "Scribus", version: "1.6.3" },
          { id: "blender", name: "Blender", version: "4.3.2" },
          { id: "darktable", name: "darktable", version: "5.0.1" },
          { id: "imagemagick", name: "ImageMagick", version: "7.1.1" },
        ],
        design_dir: "/home/demo/Ontwerpen",
        files: [
          { name: "logo-definitief.svg", path: "/home/demo/Ontwerpen/Bakkerij De Molen/logo-definitief.svg", folder: "Bakkerij De Molen", kind: "Inkscape (vector)", bytes: 48_211, modified: day(2), web_ready: false },
          { name: "flyer-voorkant.png", path: "/home/demo/Ontwerpen/Sportschool Fit/flyer-voorkant.png", folder: "Sportschool Fit", kind: "Afbeelding", bytes: 6_480_112, modified: day(5), web_ready: true },
          { name: "flyer.sla", path: "/home/demo/Ontwerpen/Sportschool Fit/flyer.sla", folder: "Sportschool Fit", kind: "Scribus (opmaak)", bytes: 212_004, modified: day(6), web_ready: false },
          { name: "illustratie-taart.kra", path: "/home/demo/Ontwerpen/Bakkerij De Molen/illustratie-taart.kra", folder: "Bakkerij De Molen", kind: "Krita", bytes: 18_220_400, modified: day(26), web_ready: false },
        ],
      };
    },
    async studioOpenFile(path) {
      if (!path.startsWith("/home/demo/Ontwerpen/")) throw "Alleen bestanden uit je map Ontwerpen kunnen hier gebruikt worden.";
    },
    async studioWebExport(path, maxPx) {
      if (!path.startsWith("/home/demo/Ontwerpen/")) throw "Alleen bestanden uit je map Ontwerpen kunnen hier gebruikt worden.";
      if (maxPx < 320 || maxPx > 4000) throw "Kies een maximale maat tussen 320 en 4000 pixels";
      if (!/\.(png|jpe?g|webp|tiff?|gif)$/i.test(path)) throw "Klaar voor web werkt met PNG, JPG, WebP, TIFF en GIF. Exporteer je ontwerp eerst als PNG";
      const stem = path.split("/").pop()!.replace(/\.[^.]+$/, "");
      append("Klaar voor web", path);
      return {
        original_bytes: 6_480_112,
        files: [
          { path: `/home/demo/Ontwerpen/Klaar-voor-web/${stem}.webp`, bytes: 182_330 },
          { path: `/home/demo/Ontwerpen/Klaar-voor-web/${stem}.jpg`, bytes: 401_908 },
        ],
      };
    },
    async lessonsOverview() {
      const day = (n: number) => new Date(Date.now() - n * 3_600_000).toISOString();
      return {
        tools: [
          { id: "impress", name: "LibreOffice Impress", version: "25.2.3" },
          { id: "obs", name: "OBS Studio", version: "30.2.3" },
          { id: "kdenlive", name: "Kdenlive", version: "24.12.3" },
          { id: "audacity", name: "Audacity", version: "3.7.3" },
          { id: "xournalpp", name: "Xournal++", version: "1.2.6" },
          { id: "calibre", name: "calibre", version: "8.5.0" },
          { id: "pdfarranger", name: "PDF Arranger", version: "1.11.0" },
        ],
        lessons_dir: "/home/demo/Lessen",
        files: [
          { name: "dag 2 - prioriteiten.odp", path: "/home/demo/Lessen/Training Timemanagement/dag 2 - prioriteiten.odp", folder: "Training Timemanagement", kind: "Presentatie", bytes: 2_412_880, modified: day(3), handout_ready: true },
          { name: "werkboek.docx", path: "/home/demo/Lessen/Training Timemanagement/werkboek.docx", folder: "Training Timemanagement", kind: "Document (Word)", bytes: 845_120, modified: day(20), handout_ready: true },
          { name: "uitleg Eisenhower-matrix.mp4", path: "/home/demo/Lessen/Online module/uitleg Eisenhower-matrix.mp4", folder: "Online module", kind: "Video", bytes: 88_204_310, modified: day(30), handout_ready: false },
        ],
      };
    },
    async lessonsOpenFile(path) {
      if (!path.startsWith("/home/demo/Lessen/")) throw "Alleen bestanden uit je map Lessen kunnen hier gebruikt worden.";
    },
    async lessonsHandout(path) {
      if (!path.startsWith("/home/demo/Lessen/")) throw "Alleen bestanden uit je map Lessen kunnen hier gebruikt worden.";
      if (!/\.(odp|pptx?|odt|docx?)$/i.test(path)) throw "Een hand-out kan van een presentatie (ODP, PPTX, PPT) of document (ODT, DOCX, DOC)";
      const stem = path.split("/").pop()!.replace(/\.[^.]+$/, "");
      append("Hand-out gemaakt", path);
      return { path: `/home/demo/Lessen/Hand-outs/${stem}.pdf`, bytes: 1_204_331 };
    },
    async lessonsQr(url) {
      const u = url.trim();
      const m = /^https?:\/\/([^/?#:\s]+)[^\s]*$/i.exec(u);
      if (!/^https?:\/\//i.test(u)) throw "Een link begint met https:// (of http://)";
      if (!m || u.length > 500) throw "Dit is geen geldige link";
      append("QR-code gemaakt", u);
      return { path: `/home/demo/Lessen/Hand-outs/qr-${m[1].toLowerCase().replace(/^www\./, "")}.svg`, bytes: 6_812 };
    },
    async growthProducts() {
      return growth.products.map((p) => ({ ...p }));
    },
    async growthSaveProduct(id, input) {
      const name = input.name.trim();
      if (!name) throw "Geef het product een naam (hooguit 150 tekens)";
      if (input.url && !/^https?:\/\//.test(input.url.trim())) throw "Een link begint met https://";
      for (const v of [input.price_cents, input.cost_cents, input.shipping_cents]) if (v !== null && v < 0) throw "Bedragen kunnen niet negatief zijn";
      if (input.shopify_id && growth.products.some((p) => p.shopify_id === input.shopify_id && p.id !== id)) throw "Dit Shopify-product staat al in de lijst";
      const t = now();
      const clean = { ...input, name, url: input.url.trim(), countries: (input.countries.trim() || "NL").toUpperCase() };
      let saved: GrowthProduct;
      if (id === null) {
        saved = { ...clean, id: ++growth.nextId, created_at: t, updated_at: t };
        growth.products.push(saved);
      } else {
        const i = growth.products.findIndex((p) => p.id === id);
        if (i < 0) throw "Product niet gevonden";
        saved = { ...growth.products[i], ...clean, updated_at: t };
        growth.products[i] = saved;
      }
      append("Groei: product opgeslagen", name);
      return { ...saved };
    },
    async growthDeleteProduct(id) {
      const p = growth.products.find((x) => x.id === id);
      if (!p) throw "Product niet gevonden";
      growth.products = growth.products.filter((x) => x.id !== id);
      growth.runs = growth.runs.filter((r) => r.product_id !== id);
      append("Groei: product verwijderd", p.name);
    },
    async growthImportShopify() {
      if (!shopSynced) return 0;
      const t = now();
      const added = shopProducts.filter((sp) => sp.status === "ACTIVE" && !growth.products.some((p) => p.shopify_id === sp.id));
      for (const sp of added) {
        growth.products.push({ ...EMPTY_GROWTH_INPUT, shopify_id: sp.id, name: sp.title, id: ++growth.nextId, created_at: t, updated_at: t });
      }
      if (added.length) append("Groei: producten uit Shopify toegevoegd", String(added.length));
      return added.length;
    },
    async growthChannels() {
      const youtube: GrowthChannel = growth.youtube
        ? { id: "youtube", name: "YouTube (plaatsen)", kind: "organisch", status: "verbonden_plaatsen", note: `Kanaal "${growth.youtube.channel_title}": plaatsen alleen na jouw goedkeuring` }
        : { id: "youtube", name: "YouTube (plaatsen)", kind: "organisch", status: "niet_gekoppeld", note: settings.youtube_client_id ? "Klik op YouTube koppelen" : "Vul je client-ID uit Google Cloud in en koppel YouTube" };
      const tiktok: GrowthChannel = growth.tiktok
        ? { id: "tiktok", name: "TikTok (plaatsen)", kind: "organisch", status: "verbonden_plaatsen", note: `Account "${growth.tiktok.display_name}": plaatsen alleen na jouw goedkeuring; privé zolang je TikTok-app niet gecontroleerd is` }
        : { id: "tiktok", name: "TikTok (plaatsen)", kind: "organisch", status: "niet_gekoppeld", note: settings.tiktok_client_key ? "Klik op TikTok koppelen" : "Maak een TikTok-app (developers.tiktok.com) en vul de client key in" };
      const pinterest: GrowthChannel = growth.pinterest
        ? { id: "pinterest", name: "Pinterest (pins)", kind: "organisch", status: "verbonden_plaatsen", note: growth.pinterest.sandbox ? `Account "${growth.pinterest.username}" in de testomgeving (sandbox): niemand ziet de pins` : `Account "${growth.pinterest.username}": pins alleen na jouw goedkeuring` }
        : { id: "pinterest", name: "Pinterest (pins)", kind: "organisch", status: "niet_gekoppeld", note: settings.pinterest_app_id ? "Klik op Pinterest koppelen" : "Maak een Pinterest-app (developers.pinterest.com) en vul het app-ID in" };
      const list = mockGrowthChannels(shopSynced);
      list.splice(6, 0, youtube, tiktok, pinterest);
      return list;
    },
    async growthUpdatePlanItem(itemId, hook, caption, cta) {
      const item = growth.plan.find((i) => i.id === itemId);
      if (!hook.trim()) throw "De opening moet 1 tot 200 tekens zijn";
      if (!item || item.status !== "concept") throw "Alleen open ideeën kunnen aangepast worden";
      Object.assign(item, { hook: hook.trim(), caption: caption.trim(), cta: cta.trim(), edited: true });
      append("Groeiplan-idee aangepast", `idee ${itemId}`);
    },
    async growthMakeVideo(itemId) {
      if (stop.active) throw "Noodstop actief: de Growth Commander is gepauzeerd";
      const item = growth.plan.find((i) => i.id === itemId);
      if (!item) throw "Idee niet gevonden";
      if (/[[\]]/.test(item.hook)) throw "Vul eerst de woorden tussen [haken] in (knop Aanpassen): ARNET verzint dat niet voor je";
      if (item.hook.length > 60) throw "Maak de opening korter (hooguit 60 tekens), zodat hij goed in beeld past";
      const product = growth.products.find((p) => p.id === item.product_id)!;
      if (!product.shopify_id) throw "Video maken kan (nog) alleen met productfoto's uit Shopify: voeg het product toe vanuit Shopify";
      const base = `/home/demo/Video's/ARNET/Groei/${product.name.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-idee-${itemId}`;
      const made: GrowthAsset[] = [
        { id: ++growth.nextItem, product_id: product.id, plan_item_id: itemId, kind: "video", path: `${base}.mp4`, bytes: 2_400_000, seconds: 12.5, created_at: now() },
        { id: ++growth.nextItem, product_id: product.id, plan_item_id: itemId, kind: "omslag", path: `${base}.jpg`, bytes: 90_000, seconds: null, created_at: now() },
      ];
      growth.assets.unshift(...made);
      append("Groei: video gemaakt", `${product.name}: 12 seconden (niets geplaatst)`, "growth");
      return made.map((x) => ({ ...x }));
    },
    async growthOpenAsset(assetId) {
      if (!growth.assets.some((x) => x.id === assetId)) throw "Bestand niet gevonden";
    },
    async growthProposeYoutube(assetId, title, description, privacy) {
      if (stop.active) throw "Noodstop actief: agents mogen niets aanvragen";
      const asset = growth.assets.find((x) => x.id === assetId);
      if (!asset || asset.kind !== "video") throw "Alleen een video kan op YouTube geplaatst worden";
      if (!growth.youtube) throw "Koppel eerst YouTube (Groei → Kanalen)";
      const t = title.trim();
      if (!t || t.length > 100) throw "De titel moet 1 tot 100 tekens zijn";
      if (/[<>]/.test(t + description)) throw "YouTube staat de tekens < en > niet toe in titel of beschrijving";
      if (/[[\]]/.test(t + description)) throw "Vul eerst de woorden tussen [haken] in";
      const busy = growth.pubs.find((x) => x.asset_id === assetId && !["afgewezen", "mislukt"].includes(x.status));
      if (busy) throw `Deze video staat al op de lijst voor YouTube (status: ${busy.status}); dezelfde video gaat er niet twee keer op`;
      const a: Approval = {
        id: approvals.length + 500,
        task_id: 0,
        agent_id: "growth",
        agent_name: "Growth Commander",
        kind: "actie",
        title: `Video plaatsen op YouTube: "${t}"`,
        detail: `Kanaal "${growth.youtube.channel_title}" · zichtbaarheid: ${privacy}. Let op: Google zet video's van een nog niet gecontroleerd (geaudit) API-project altijd op privé.`,
        amount_cents: null,
        platform: null,
        platform_label: null,
        status: "wacht",
        reason: null,
        created_at: now(),
        decided_at: null,
        decided_by: null,
        executed_at: null,
      };
      approvals.unshift(a);
      const pub: GrowthPublication = {
        id: ++growth.nextItem,
        product_id: asset.product_id,
        asset_id: assetId,
        plan_item_id: asset.plan_item_id,
        platform: "youtube",
        title: t,
        description,
        privacy,
        status: "wacht_op_goedkeuring",
        approval_id: a.id,
        external_id: null,
        url: null,
        platform_status: null,
        views: null,
        likes: null,
        comments: null,
        stats_at: null,
        error: null,
        created_at: now(),
        published_at: null,
        auto: false,
        target: null,
        link: null,
      };
      growth.pubs.unshift(pub);
      append("Goedkeuring gevraagd", a.title, "Growth Commander");
      return { ...pub };
    },
    async growthCalendar(from) {
      const ideas: GrowthCalendarEntry[] = growth.plan
        .filter((i) => i.day >= from)
        .map((i) => ({ day: i.day, product_id: i.product_id, product_name: growth.products.find((p) => p.id === i.product_id)?.name ?? "", kind: "idee", title: i.hook, channel: i.channel, status: i.status, url: null }));
      const pubs: GrowthCalendarEntry[] = growth.pubs.map((x) => ({
        day: (x.published_at ?? x.created_at).slice(0, 10),
        product_id: x.product_id,
        product_name: growth.products.find((p) => p.id === x.product_id)?.name ?? "",
        kind: "publicatie",
        title: x.title,
        channel: { youtube: "YouTube", tiktok: "TikTok", pinterest: "Pinterest" }[x.platform],
        status: x.status,
        url: x.url,
      }));
      return [...ideas, ...pubs.filter((x) => x.day >= from)].sort((x, y) => x.day.localeCompare(y.day));
    },
    async growthPlaybooks() {
      return GROWTH_PLAYBOOKS.map((p) => ({ ...p }));
    },
    async growthTiktokState() {
      return { client_key: settings.tiktok_client_key, secret_saved: secrets.has("tiktok_client_secret"), account: growth.tiktok ? { ...growth.tiktok } : null };
    },
    async growthTiktokConnect() {
      if (!settings.tiktok_client_key.trim()) throw "Vul eerst de client key van je TikTok-app in";
      if (!secrets.has("tiktok_client_secret")) throw "Sla eerst het client secret van je TikTok-app op";
      growth.tiktok = { open_id: "demo", display_name: "Demo-account", connected_at: now() };
      secrets.add("tiktok_refresh_token");
      append("TikTok gekoppeld", "account Demo-account (plaatsen alleen na goedkeuring)");
      return { ...growth.tiktok };
    },
    async growthTiktokDisconnect() {
      growth.tiktok = null;
      secrets.delete("tiktok_refresh_token");
      append("TikTok ontkoppeld", "toegang ingetrokken");
    },
    async growthProposeTiktok(assetId, caption, privacy) {
      if (stop.active) throw "Noodstop actief: agents mogen niets aanvragen";
      const asset = growth.assets.find((x) => x.id === assetId);
      if (!asset || asset.kind !== "video") throw "Alleen een video kan op TikTok geplaatst worden";
      if (!growth.tiktok) throw "Koppel eerst TikTok (Groei → TikTok)";
      const c = caption.trim();
      if (!c || c.length > 2200) throw "De tekst onder de video is 1 tot 2200 tekens";
      if (/[[\]]/.test(c)) throw "Vul eerst de woorden tussen [haken] in";
      return mockPropose(asset, "tiktok", c, "", privacy, null, null, `Video plaatsen op TikTok: "${c.slice(0, 60)}"`, `Account "${growth.tiktok.display_name}" · zichtbaarheid: ${privacy === "public" ? "openbaar" : "privé (alleen jij)"}. Let op: zolang je TikTok-app niet door TikTok is gecontroleerd (audit), plaatst TikTok alles privé en alleen op een privé-account.`);
    },
    async growthPinterestState() {
      return { app_id: settings.pinterest_app_id, secret_saved: secrets.has("pinterest_app_secret"), sandbox: settings.pinterest_sandbox, account: growth.pinterest ? { ...growth.pinterest } : null };
    },
    async growthPinterestConnect() {
      if (!settings.pinterest_app_id.trim()) throw "Vul eerst het app-ID van je Pinterest-app in";
      if (!secrets.has("pinterest_app_secret")) throw "Sla eerst het app secret van je Pinterest-app op";
      growth.pinterest = { username: "demo", sandbox: settings.pinterest_sandbox, board_id: "b1", board_name: "ARNET test", connected_at: now() };
      secrets.add("pinterest_refresh_token");
      append("Pinterest gekoppeld", `account demo${settings.pinterest_sandbox ? " in de testomgeving (sandbox)" : ""} (pins alleen na goedkeuring)`);
      return { ...growth.pinterest };
    },
    async growthPinterestDisconnect() {
      growth.pinterest = null;
      secrets.delete("pinterest_refresh_token");
      append("Pinterest ontkoppeld", "sleutel gewist");
    },
    async growthPinterestBoards() {
      if (!growth.pinterest) throw "Pinterest is niet (meer) gekoppeld";
      return [
        { id: "b1", name: "ARNET test" },
        { id: "b2", name: "Producten" },
      ];
    },
    async growthPinterestSetBoard(board) {
      if (!growth.pinterest) throw "Koppel eerst Pinterest";
      Object.assign(growth.pinterest, { board_id: board.id, board_name: board.name });
      append("Pinterest-bord gekozen", board.name);
      return { ...growth.pinterest };
    },
    async growthProposePinterest(assetId, title, description) {
      if (stop.active) throw "Noodstop actief: agents mogen niets aanvragen";
      const asset = growth.assets.find((x) => x.id === assetId);
      if (!asset || asset.kind !== "omslag") throw "Op Pinterest komt de omslagafbeelding van een video (maak eerst de video)";
      if (!growth.pinterest) throw "Koppel eerst Pinterest (Groei → Pinterest)";
      if (!growth.pinterest.board_id) throw "Kies eerst een Pinterest-bord";
      const product = growth.products.find((p) => p.id === asset.product_id)!;
      if (!product.url.trim()) throw "Vul eerst de productlink in (Gegevens aanpassen): een pin verwijst naar je product";
      const t = title.trim();
      if (!t || t.length > 100) throw "De titel van een pin is 1 tot 100 tekens";
      if (description.trim().length > 500) throw "De beschrijving van een pin is hooguit 500 tekens";
      if (/[[\]]/.test(t + description)) throw "Vul eerst de woorden tussen [haken] in";
      const link = `${product.url.trim()}${product.url.includes("?") ? "&" : "?"}utm_source=pinterest&utm_medium=social&utm_campaign=arnet-groei`;
      const where = growth.pinterest.sandbox ? "de testomgeving (sandbox) — niemand ziet deze pin" : "je echte Pinterest-account";
      return mockPropose(asset, "pinterest", t, description.trim(), "public", growth.pinterest.board_id, link, `Pin maken op Pinterest: "${t}"`, `Account "${growth.pinterest.username}" · bord "${growth.pinterest.board_name}" · in ${where} · link: ${link}`);
    },
    async growthMemory(productId) {
      const lessons = growth.lessons.filter((l) => productId === null || l.product_id === productId || l.product_id === null).sort((x, y) => y.id - x.id);
      return {
        lessons: lessons.map((l) => ({ ...l })),
        insights: [],
        note: `Nog te weinig om te vergelijken: ${growth.pubs.filter((x) => x.status === "geplaatst" && x.views !== null).length} geplaatste video('s) met cijfers. ARNET vergelijkt pas soorten video's als er van minstens twee soorten elk 2 video's met cijfers zijn.`,
      };
    },
    async growthLessonAdd(productId, title, detail) {
      const t = title.trim();
      if (!t || t.length > 120) throw "Schrijf de les in één korte zin (hooguit 120 tekens)";
      const product = productId === null ? null : growth.products.find((p) => p.id === productId);
      const l: Lesson = { id: ++growth.nextItem, product_id: productId, product_name: product?.name ?? null, source: "gebruiker", title: t, detail: detail.trim(), created_at: now() };
      growth.lessons.push(l);
      append("Les toegevoegd aan het groeigeheugen", t);
      return { ...l };
    },
    async growthLessonDelete(id) {
      const l = growth.lessons.find((x) => x.id === id);
      if (!l) throw "Les niet gevonden";
      growth.lessons = growth.lessons.filter((x) => x.id !== id);
      append("Les verwijderd uit het groeigeheugen", l.title);
    },
    async growthYoutubeState() {
      return { client_id: settings.youtube_client_id, secret_saved: secrets.has("youtube_client_secret"), account: growth.youtube ? { ...growth.youtube } : null };
    },
    async growthYoutubeConnect() {
      if (!settings.youtube_client_id) throw "Vul eerst je YouTube-client-ID in";
      if (!secrets.has("youtube_client_secret")) throw "Sla eerst het client-secret op";
      growth.youtube = { channel_id: "UCdemo", channel_title: "Demokanaal", connected_at: now() };
      secrets.add("youtube_refresh_token");
      append("YouTube gekoppeld", "kanaal Demokanaal (plaatsen alleen na goedkeuring)");
      return { ...growth.youtube };
    },
    async growthYoutubeDisconnect() {
      growth.youtube = null;
      secrets.delete("youtube_refresh_token");
      append("YouTube ontkoppeld", "toegang ingetrokken");
    },
    async growthYoutubeStats() {
      if (!growth.youtube) throw "YouTube is niet (meer) gekoppeld";
      const placed = growth.pubs.filter((x) => x.external_id);
      for (const x of placed) Object.assign(x, { views: (x.views ?? 0) + 25, likes: x.likes ?? 1, comments: x.comments ?? 0, stats_at: now() });
      append("YouTube-cijfers gelezen", `${placed.length} video('s)`, "growth");
      return placed.length;
    },
    async growthOverview(id) {
      const product = growth.products.find((p) => p.id === id);
      if (!product) throw "Product niet gevonden";
      const runs = growth.runs.filter((r) => r.product_id === id).sort((x, y) => y.id - x.id);
      const latest = runs.find((r) => r.status === "klaar") ?? null;
      return {
        product: { ...product },
        mode: settings.growth_mode,
        economics: mockEconomics(product, shopSynced ? shopProducts.find((p) => p.id === product.shopify_id) : undefined, costs),
        latest,
        findings: latest ? (growth.findings.get(latest.id) ?? []) : [],
        runs,
        plan: growth.plan.filter((i) => i.product_id === id).map(({ product_id: _, ...i }) => i),
        assets: growth.assets.filter((x) => x.product_id === id).map((x) => ({ ...x })),
        publications: growth.pubs.filter((x) => x.product_id === id).map((x) => ({ ...x })),
      };
    },
    async growthAnalyze(id) {
      if (stop.active) throw "Noodstop actief: de Growth Commander is gepauzeerd";
      const product = growth.products.find((p) => p.id === id);
      if (!product) throw "Product niet gevonden";
      const shop = shopSynced ? shopProducts.find((p) => p.id === product.shopify_id) : undefined;
      const { diagnosis, findings } = mockAnalyze(product, shop, costs);
      const problems = findings.filter((f) => f.severity === "probleem").length;
      const unknown = findings.filter((f) => f.certainty === "geen_gegevens").length;
      const run: GrowthRun = {
        id: ++growth.nextRun,
        product_id: id,
        status: "klaar",
        started_at: now(),
        finished_at: now(),
        diagnosis,
        diagnosis_text: GROWTH_DIAGNOSES[diagnosis],
        summary: `${GROWTH_DIAGNOSES[diagnosis]} · ${problems === 1 ? "1 probleem" : `${problems} problemen`} · ${unknown === 1 ? "1 onderdeel" : `${unknown} onderdelen`} zonder gegevens`,
        error: null,
        trigger: "gebruiker",
      };
      growth.runs.push(run);
      growth.findings.set(run.id, findings);
      append("Groei-analyse gedaan", `${product.name}: ${run.summary}`, "growth");
      return { ...run };
    },
    async growthMakePlan(id, start, playbookId) {
      if (stop.active) throw "Noodstop actief: de Growth Commander is gepauzeerd";
      const product = growth.products.find((p) => p.id === id);
      if (!product) throw "Product niet gevonden";
      const pb = playbookId ? GROWTH_PLAYBOOKS.find((x) => x.id === playbookId) : (GROWTH_PLAYBOOKS.find((x) => x.goal === product.goal) ?? GROWTH_PLAYBOOKS[0]);
      if (!pb) throw `Onbekend playbook: ${playbookId}`;
      const base = new Date(`${start}T12:00:00`);
      if (Number.isNaN(base.getTime())) throw "Ongeldige startdatum";
      growth.plan = growth.plan.filter((i) => !(i.product_id === id && i.status === "concept"));
      const link = product.url || "de link in je bio";
      for (const [offset, channel, format, hook] of pb.steps) {
        const d = new Date(base.getTime() + offset * 86_400_000);
        const h = hook.replace("{name}", product.name);
        growth.plan.push({
          id: ++growth.nextItem,
          product_id: id,
          day: d.toISOString().slice(0, 10),
          channel,
          format,
          hook: h,
          caption: `${h}\n\n[Eén zin over wat ${product.name} voor jou doet.]`,
          cta: pb.cta.replace("{name}", product.name).replace("{link}", link),
          source: "sjabloon",
          status: "concept",
          edited: false,
          playbook: pb.id,
        });
      }
      append("Plan zonder budget gemaakt", `${product.name}: playbook "${pb.name}", ${pb.steps.length} ideeën (sjabloon); niets geplaatst`, "growth");
      return growth.plan.filter((i) => i.product_id === id).sort((x, y) => x.day.localeCompare(y.day) || x.id - y.id).map(({ product_id: _, ...i }) => i);
    },
    async growthPlanStatus(itemId, status) {
      const item = growth.plan.find((i) => i.id === itemId);
      if (!item) throw "Idee niet gevonden";
      item.status = status;
      append("Groeiplan bijgewerkt", `idee ${itemId}: ${status}`);
    },
    async growthExperiments(productId) {
      return growth.experiments.filter((e) => productId === null || e.product_id === productId).sort((x, y) => Number(y.status === "loopt") - Number(x.status === "loopt") || y.id - x.id).map(mockExperimentView);
    },
    async growthExperimentCreate(input) {
      const name = input.name.trim();
      const hypothesis = input.hypothesis.trim();
      if (!name || name.length > 80) throw "Geef het experiment een naam (hooguit 80 tekens)";
      if (hypothesis.length < 10 || hypothesis.length > 500) throw "Schrijf de hypothese op: wat verwacht je en waarom? (10 tot 500 tekens)";
      const variants = input.variants.map((v) => v.trim());
      if (variants.length < 2 || variants.length > 3) throw "Een experiment heeft 2 of 3 varianten";
      if (variants.some((v) => !v || v.length > 200)) throw "Beschrijf elke variant (hooguit 200 tekens)";
      if (new Set(variants.map((v) => v.toLowerCase())).size !== variants.length) throw "Twee varianten zijn hetzelfde; dan valt er niets te vergelijken";
      if (!(input.min_per_variant >= 30 && input.min_per_variant <= 100_000)) throw "De minimale steekproef ligt tussen 30 en 100.000 bezoekers per variant";
      const product = growth.products.find((p) => p.id === input.product_id);
      if (!product) throw "Product niet gevonden";
      const id = ++growth.nextItem;
      const e: Experiment = {
        id,
        product_id: product.id,
        product_name: product.name,
        name,
        hypothesis,
        min_per_variant: input.min_per_variant,
        status: "loopt",
        winner_id: null,
        conclusion: "",
        start_day: now().slice(0, 10),
        created_at: now(),
        checked_at: null,
        ended_at: null,
        variants: variants.map((description, i) => {
          const label = "ABC"[i];
          const campaign = `arnet-exp-${id}-${label.toLowerCase()}`;
          return {
            id: ++growth.nextItem,
            label,
            description,
            campaign,
            link: product.url ? `${product.url}?utm_source=arnet&utm_medium=experiment&utm_campaign=${campaign}&utm_content=${label.toLowerCase()}` : null,
            visitors: null,
            conversions: null,
            source: "geen",
            rate_pct: null,
          };
        }),
        verdict: { state: "geen_gegevens", text: "", p_value: null, winner: null },
      };
      growth.experiments.push(e);
      append("Experiment gestart", `${product.name}: ${name} (${variants.length} varianten, minimaal ${input.min_per_variant} bezoekers per variant)`);
      return mockExperimentView(e);
    },
    async growthExperimentManual(variantId, visitors, conversions) {
      const e = growth.experiments.find((x) => x.variants.some((v) => v.id === variantId));
      if (!e) throw "Deze variant bestaat niet";
      if (e.status !== "loopt") throw "Dit experiment is afgerond; de cijfers liggen vast";
      const v = e.variants.find((x) => x.id === variantId)!;
      if (visitors === null) {
        Object.assign(v, { visitors: null, conversions: null, source: "geen" });
      } else {
        const c = conversions ?? 0;
        if (visitors < 0 || c < 0 || c > visitors) throw "Aankopen kunnen niet negatief zijn en niet meer dan het aantal bezoekers";
        Object.assign(v, { visitors, conversions: c, source: "handmatig" });
      }
      append("Experimentcijfers ingevuld", `experiment ${e.id}, variant ${v.label}`);
      return mockExperimentView(e);
    },
    async growthExperimentEvaluate(id) {
      const e = growth.experiments.find((x) => x.id === id);
      if (!e) throw `Experiment ${id} bestaat niet`;
      if (e.status !== "loopt") return mockExperimentView(e);
      e.checked_at = now();
      const v = experimentVerdict(e.variants, e.min_per_variant);
      if (v.state === "winnaar" || v.state === "geen_verschil") {
        e.status = v.state;
        e.winner_id = e.variants.find((x) => x.label === v.winner)?.id ?? null;
        e.conclusion = v.text;
        e.ended_at = now();
        append(v.state === "winnaar" ? "Experiment afgerond: winnaar" : "Experiment afgerond: geen verschil", `${e.product_name} — ${e.name}: ${v.text}`);
        const w = e.variants.find((x) => x.id === e.winner_id);
        growth.lessons.push({
          id: ++growth.nextItem,
          product_id: e.product_id,
          product_name: e.product_name,
          source: "experiment",
          title: w ? `"${e.name}": variant ${w.label} wint (${w.description})` : `"${e.name}": geen betrouwbaar verschil tussen de varianten`,
          detail: `Hypothese: ${e.hypothesis} — ${v.text}`,
          created_at: now(),
        });
        append("Les bewaard in het groeigeheugen", w ? `"${e.name}": variant ${w.label} wint (${w.description})` : e.name, "growth");
      }
      return mockExperimentView(e);
    },
    async growthExperimentStop(id) {
      const e = growth.experiments.find((x) => x.id === id);
      if (!e || e.status !== "loopt") throw "Dit experiment loopt niet meer";
      e.status = "gestopt";
      e.conclusion = `Gestopt door jou, zonder conclusie. Stand op dat moment: ${experimentVerdict(e.variants, e.min_per_variant).text}`;
      e.ended_at = now();
      append("Experiment gestopt", `${e.product_name} — ${e.name}`);
      return mockExperimentView(e);
    },
    async growthTrends() {
      const notes: string[] = [];
      const signals: TrendRadar["signals"] = [];
      const d = (n: number) => new Date(Date.now() - n * 86_400_000).toISOString().slice(0, 10);
      if (growth.measureSynced) {
        signals.push({ source: "zoekwoorden", key: "bamboe telefoonhoes", direction: "stijgt", now: 300, before: 100, unit: "vertoningen", period_now: `${d(31)} t/m ${d(3)}`, period_before: `${d(59)} t/m ${d(32)}`, text: "\"bamboe telefoonhoes\": 100 → 300 vertoningen in Google (+200%)." });
      } else {
        notes.push("Zoekwoord-trends: koppel Search Console en haal de cijfers op (Groei → Meten).");
      }
      if (!shopSynced) notes.push("Verkoop-trends: koppel Shopify (Instellingen) zodat ARNET je verkopen kan lezen.");
      notes.push("Trends buiten je winkel (Google Trends, TikTok) hebben geen gratis officiële koppeling; ARNET laat die bewust weg in plaats van te gokken.");
      return { signals, notes };
    },
    async growthMeasureOverview() {
      const synced = growth.measureSynced;
      const today = new Date();
      const d = (n: number) => new Date(today.getTime() - n * 86_400_000).toISOString().slice(0, 10);
      return {
        connected: growth.measureConnected,
        last_sync: synced ? now() : null,
        last_error: null,
        period_from: synced ? d(28) : null,
        period_to: synced ? d(1) : null,
        gsc_from: synced ? d(31) : null,
        gsc_to: synced ? d(3) : null,
        traffic: synced
          ? [
              { source: "google", medium: "organic", campaign: "(organic)", sessions: 120, engaged: 80, purchases: 2, revenue_cents: 4990 },
              { source: "instagram", medium: "social", campaign: "najaar", sessions: 40, engaged: 12, purchases: 0, revenue_cents: 0 },
            ]
          : [],
        queries: synced ? [{ key: "bamboe telefoonhoes", clicks: 7, impressions: 300, position: 6.1 }] : [],
        comparison: synced
          ? { from: d(7), to: d(1), store_orders: shopSynced ? 1 : null, meta_purchases: adsSynced ? 5 : null, ga4_purchases: 1, ga4_sessions: 50, warnings: adsSynced && shopSynced ? ["Meta telt meer aankopen dan de winkel heeft: waarschijnlijk dubbel geteld (pixel en Conversions API zonder deduplicatie) of andere tijdzone."] : [] }
          : null,
      };
    },
    async growthMeasureConnect() {
      if (!settings.youtube_client_id) throw "Vul eerst het client-ID van je Google Cloud-project in (Groei → YouTube koppelen)";
      if (!secrets.has("youtube_client_secret")) throw "Sla eerst het client-secret van je Google Cloud-project op";
      growth.measureConnected = true;
      secrets.add("google_measure_refresh_token");
      append("Google Analytics/Search Console gekoppeld", "alleen lezen");
    },
    async growthMeasureDisconnect() {
      growth.measureConnected = false;
      growth.measureSynced = false;
      secrets.delete("google_measure_refresh_token");
      append("Google Analytics/Search Console ontkoppeld", "toegang ingetrokken");
    },
    async growthMeasureSync() {
      if (!growth.measureConnected) throw "Google Analytics/Search Console is niet (meer) gekoppeld";
      if (!settings.ga4_property_id && !settings.search_console_site) throw "Vul eerst het GA4-property-ID of het Search Console-eigendom in";
      growth.measureSynced = true;
      const text = "GA4: 2 bronnen, 2 pagina's · Search Console: 1 pagina's";
      append("Meetgegevens opgehaald", text, "growth");
      return text;
    },
    async growthAdActions() {
      return growth.adActions.map((x) => ({ ...x }));
    },
    async growthStopLossHits() {
      if (settings.stop_loss_cents <= 0) return [];
      return marketingOverview()
        .campaigns.filter((c) => c.status === "ACTIVE" && c.spend_cents >= settings.stop_loss_cents)
        .map((c) => ({ campaign_id: c.id, campaign_name: c.name, spend_cents: c.spend_cents, value_cents: c.value_cents, roas_pct: Math.floor((c.value_cents * 100) / Math.max(1, c.spend_cents)) }))
        .filter((h) => h.roas_pct < settings.stop_loss_min_roas_pct);
    },
    async growthProposePause(campaignId, reason) {
      if (stop.active) throw "Noodstop actief: agents mogen niets aanvragen";
      const c = marketingOverview().campaigns.find((x) => x.id === campaignId);
      if (!c) throw "Onbekende campagne — haal eerst de advertentiecijfers op bij Marketing";
      const open = growth.adActions.find((x) => x.campaign_id === campaignId && ["wacht_op_goedkeuring", "bezig"].includes(x.status));
      if (open) throw `Voor deze campagne loopt al een actie (status: ${open.status})`;
      const a: Approval = {
        id: approvals.length + 700,
        task_id: 0,
        agent_id: "growth",
        agent_name: "Growth Commander",
        kind: "actie",
        title: `Meta-campagne pauzeren: "${c.name}"`,
        detail: `${reason.trim() || "Op verzoek van de gebruiker"}. Pauzeren stopt de uitgaven; terugzetten kan in Meta Advertentiebeheer.`,
        amount_cents: null,
        platform: "meta_ads",
        platform_label: "Meta Ads",
        status: "wacht",
        reason: null,
        created_at: now(),
        decided_at: null,
        decided_by: null,
        executed_at: null,
      };
      approvals.unshift(a);
      const action: AdAction = {
        id: ++growth.nextItem,
        campaign_id: campaignId,
        campaign_name: c.name,
        action: "pauzeren",
        reason: reason.trim() || "Op verzoek van de gebruiker",
        trigger: "gebruiker",
        auto: false,
        status: "wacht_op_goedkeuring",
        approval_id: a.id,
        verified_status: null,
        error: null,
        created_at: now(),
        executed_at: null,
      };
      growth.adActions.unshift(action);
      append("Goedkeuring gevraagd", a.title, "Growth Commander");
      return { ...action };
    },
    async recommendedApps() {
      const ids = MOCK_RECOMMENDED[edition.id] ?? [...new Set(Object.values(MOCK_RECOMMENDED).flat())];
      return ids.map((id) => ({ id, ...MOCK_APPS[id], installed: mockInstalled.has(id) }));
    },
    async recommendedOpen(id) {
      const ids = MOCK_RECOMMENDED[edition.id] ?? Object.values(MOCK_RECOMMENDED).flat();
      if (!ids.includes(id)) throw "Deze app staat niet in de lijst van jouw editie";
      append("Aanbevolen app geopend in Ontdekken", id);
    },
    async mediaOverview() {
      const day = (n: number) => new Date(Date.now() - n * 3_600_000).toISOString();
      return {
        tools: [
          { id: "audacity", name: "Audacity", version: "3.7.3" },
          { id: "ardour", name: "Ardour", version: "8.12.0" },
          { id: "kdenlive", name: "Kdenlive", version: "24.12.3" },
          { id: "obs", name: "OBS Studio", version: "30.2.3" },
          { id: "handbrake", name: "HandBrake", version: "1.9.2" },
          { id: "subtitleeditor", name: "Subtitle Editor", version: "0.54.0" },
          { id: "kid3", name: "Kid3 (tags)", version: "3.9.6" },
          { id: "ffmpeg", name: "FFmpeg", version: "7.1.1" },
        ],
        media_dir: "/home/demo/Producties",
        files: [
          { name: "aflevering 12 - ruwe opname.wav", path: "/home/demo/Producties/De Ondernemerspodcast/aflevering 12 - ruwe opname.wav", folder: "De Ondernemerspodcast", kind: "Audio", bytes: 329_211_904, modified: day(4), podcast_ready: true },
          { name: "aflevering 12.ardour", path: "/home/demo/Producties/De Ondernemerspodcast/aflevering 12.ardour", folder: "De Ondernemerspodcast", kind: "Ardour-sessie", bytes: 182_330, modified: day(5), podcast_ready: false },
          { name: "interview bouwgroep.mp4", path: "/home/demo/Producties/Bouwgroep Jansen/interview bouwgroep.mp4", folder: "Bouwgroep Jansen", kind: "Video", bytes: 1_204_331_002, modified: day(30), podcast_ready: true },
        ],
      };
    },
    async mediaOpenFile(path) {
      if (!path.startsWith("/home/demo/Producties/")) throw "Alleen bestanden uit je map Producties kunnen hier gebruikt worden.";
    },
    async mediaPodcast(path) {
      if (!path.startsWith("/home/demo/Producties/")) throw "Alleen bestanden uit je map Producties kunnen hier gebruikt worden.";
      if (!/\.(wav|flac|mp3|m4a|ogg|opus|aac|mp4|mkv|mov|webm)$/i.test(path)) throw "Podcast klaar werkt met audio (WAV, FLAC, MP3, M4A, OGG, Opus, AAC) of video (MP4, MKV, MOV, WebM)";
      const stem = path.split("/").pop()!.replace(/\.[^.]+$/, "");
      append("Podcast klaar", path);
      return { path: `/home/demo/Producties/Klaar/${stem}.mp3`, bytes: 29_843_120, seconds: 1865.5, loudness_before: -23.4, loudness_after: -16.0 };
    },
    async streamOverview() {
      const sessions = markers.length ? [{ session: SESSION, markers: [...markers] }] : [];
      return {
        obs: obsStatus(),
        upcoming: [...streams].sort((a, b) => a.starts_at.localeCompare(b.starts_at)),
        sessions,
        chat: { channel: settings.twitch_channel || null, connected_at: settings.twitch_channel ? now() : null, last_error: null, messages: chatMessages() },
      };
    },
    async streamPlan(s) {
      if (!s.title.trim()) throw "Vul een titel in (hooguit 100 tekens)";
      const t = new Date(s.starts_at);
      if (Number.isNaN(t.getTime())) throw "Vul een geldige datum en tijd in";
      if (s.duration_mins < 10 || s.duration_mins > 720) throw "Duur moet tussen 10 en 720 minuten liggen";
      const p: PlannedStream = { id: streams.length + 1, ...s, title: s.title.trim(), starts_at: t.toISOString(), checklist: CHECKLIST.map((text) => ({ text, done: false })) };
      streams.push(p);
      append("Livestream gepland", `${p.title} (${s.platform}, ${s.starts_at})`);
      return p;
    },
    async streamSetCheck(id, index, done) {
      const s = streams.find((x) => x.id === id);
      if (!s || !s.checklist[index]) throw "Onbekend punt op de checklist";
      s.checklist[index].done = done;
    },
    async streamDelete(id) {
      const i = streams.findIndex((x) => x.id === id);
      if (i < 0) throw "Onbekende stream";
      append("Livestream geschrapt", streams[i].title);
      streams.splice(i, 1);
    },
    async streamConcept(id) {
      const s = streams.find((x) => x.id === id);
      if (!s) throw "Onbekende stream";
      const shop = settings.company_name || "onze webshop";
      return [`🔴 LIVE: ${s.title}`, `Kom live kijken bij ${shop}!\n\nStel je vragen in de chat — we beantwoorden ze live.\n\nBestellen? De link naar de winkel staat hieronder.`];
    },
    async streamObsAutoconnect() {
      settings.obs_enabled = true;
      settings.obs_url = "ws://127.0.0.1:4455";
      secrets.add("obs_password");
      append("OBS automatisch gekoppeld", "WebSocket-server aan op poort 4455, nieuw wachtwoord gemaakt, wachtwoord in de keyring");
      return "OBS is gekoppeld (nieuw wachtwoord gemaakt). Open OBS: de Stream-assistent leest vanaf nu mee.";
    },
    async streamObsCheck() {
      if (!settings.obs_enabled) throw "Zet eerst OBS meelezen aan bij Instellingen → Livestream";
      obsChecked = true;
      return obsStatus();
    },
    async streamMark(label) {
      const st = obsStatus();
      if (!settings.obs_enabled) throw "Zet eerst OBS meelezen aan bij Instellingen → Livestream";
      if (!st.recording) throw "OBS neemt nu niet op — markeren werkt alleen tijdens een opname";
      const m: StreamMarker = { id: markers.length + 1, session: SESSION, offset_secs: st.record_secs, at: now(), label: label.trim(), clip_path: null };
      markers.push(m);
      append("Moment gemarkeerd", `${Math.floor(m.offset_secs / 60)}:${String(Math.floor(m.offset_secs % 60)).padStart(2, "0")} in de opname`, "Stream-assistent");
      return m;
    },
    async streamMakeClips(session) {
      const todo = markers.filter((m) => m.session === session && !m.clip_path);
      if (!todo.length) throw "Alle momenten van deze stream hebben al een clip";
      const out = todo.map((m, i) => {
        m.clip_path = `${VIDEO_DIR}/opname-clips/moment-${String(i + 1).padStart(2, "0")}.mp4`;
        addVideo(`moment-${String(i + 1).padStart(2, "0")}.mp4`);
        return { path: m.clip_path, seconds: 45, detail: m.label, caption: null };
      });
      append("Clips gemaakt", `${out.length} clip(s)`, "Stream-assistent");
      return out;
    },
    async shopifyOrders() {
      return shopSynced
        ? [{ id: "1", name: "#1001", created_at: now(), financial_status: "PAID", cancelled: false, total_cents: 4990 }]
        : [];
    },
  };
}

const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const backend: Backend = inTauri ? tauriBackend : createMockBackend();

/** Tauri geeft fouten als tekst terug; maak er altijd een leesbare melding van. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Onbekende fout";
}
