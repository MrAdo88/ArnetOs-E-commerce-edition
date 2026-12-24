// Verbinding met de Rust-kant (Tauri). Buiten Tauri (browser, tests) wordt een
// nep-backend in het geheugen gebruikt, zodat de interface zonder app te bekijken is.

import { Channel, invoke } from "@tauri-apps/api/core";
import { createMockBackend } from "./mock";
import { announceSecretsChanged } from "./events";
import type {
  BrowserDownload,
  CompetitorSnapshot,
  CompetitorWatch,
  NewCompetitorWatch,
  ReminderChainOverview,
  CeoScorecard,
  Retainer,
  NewRetainer,
  ComputerBackup,
  ExposureToolsReport,
  ExposureMediaMetadata,
  ExposureCampaign,
  ExposureCampaignInput,
  ExposureAsset,
  ExposureAssetInput,
  ExposureCampaignOverview,
  ExposureDealCalcInput,
  ExposureDealCalcResult,
  ExposureProspect,
  ExposureNewProspectInput,
  ExposureDiscoverRequest,
  ExposureDiscoverReport,
  ExposureOutreach,
  ExposureDraftBatchInput,
  ExposureDraftBatchResult,
  ExposureOutreachReplyInput,
  ExposureDeal,
  ExposureNewDealInput,
  ExposureClipVerification,
  ExposureVerifyClipInput,
  ExposureOwnChannelStatus,
  ExposurePublication,
  ExposureNewPublicationInput,
  ExposureClipBuildInput,
  ExposureClipBuildResult,
  ExposureManualExportPack,
  ExposurePlan,
  ExposurePlanDetail,
  ExposurePlanStep,
  ExposurePlanTickResult,
  ExposureQuickLaunchInput,
  ExposureQuickLaunchResult,
  ComputerFolder,
  ComputerProgram,
  ComputerOverview,
  AnalysisPreview,
  Agent,
  AgentBulkResult,
  AiRegisterEntry,
  ModelReassignment,
  AgentConfig,
  AgentLine,
  AgentPresets,
  AgentSettingsBundle,
  AgentTestResult,
  StoredAgentConfig,
  FinopsPolicy,
  FinopsReservation,
  PublicPriceReference,
  ModelReference,
  FinopsReconcileCandidate,
  FinopsVerifiedReceipt,
  FinopsAccountCostSnapshot,
  FinopsAccountCostCapture,
  FinopsAuditReport,
  NewWork,
  Automation,
  AutomationRun,
  WorkflowSuggestion,
  DashboardKpis,
  FileEntry,
  FilesOverview,
  Todo,
  WorkspaceOverview,
  BackgroundChoices,
  BackgroundStatus,
  NewAutomation,
  WorkItem,
  LeerbankOverzicht,
  WorkRating,
  WorkOverview,
  WorkStep,
  ResourceMonitor,
  SessieOverzicht,
  SessieVerwijzingen,
  ToolLatency,
  ToolEntry,
  DevActivity,
  CodeerHulp,
  ShellLine,
  VoiceInfo,
  VoiceOpts,
  VoiceLibraryOverview,
  DesignPreview,
  SoftwareRegistry,
  PastConversationHit,
  SessieGeheugen,
  SessieStatus,
  CommanderPlan,
  CommanderProposal,
  CommanderStarted,
  CommanderSkill,
  CommanderWorkflow,
  ConnectorServer,
  ServerPackStatus,
  NewConnector,
  WorkTool,
  CreativeAsset,
  CreativeJob,
  CreativeMontage,
  CreativeOverview,
  CreativeParams,
  CreativeProject,
  CreativePublication,
  CreativeScene,
  Improvement,
  QuickResult,
  AiProvider,
  ContentPost,
  ResearchSource,
  PublicKnowledgeHit,
  PublicPracticeQuestion,
  AppAction,
  McpInfo,
  McpSelfTest,
  TunnelStatus,
  McpPending,
  McpOAuthClient,
  BrowserTab,
  EmbedBounds,
  Bookmark,
  Visit,
  BrowserWorkspace,
  PageAnswer,
  AiConnectOverview,
  ArnetLlmModel,
  ArnetLlmCatalogEntry,
  AssistantAttachment,
  AssistantConversation,
  AssistantView,
  ArnetLlmCatalogProgress,
  ArnetLlmRuntimeInfo,
  ArnetLlmPlan,
  ArnetLlmPreview,
  PullProgress,
  Benchmark,
  AppAccount,
  AppsOverview,
  AppWebhook,
  MailItem,
  EventItem,
  FileItem,
  NotionPage,
  Listed,
  ResearchResult,
  ResearchAnswer,
  FlashCard,
  QuickTask,
  LearnHit,
  LearnLesson,
  LearnOverview,
  LearnSource,
  LearnStatus,
  NewLearnSource,
  ImproveOverview,
  ImprovePolicy,
  Memory,
  NewMemory,
  EvalCase,
  EvalMethod,
  EvalMode,
  EvalOverview,
  AgentEvalSummary,
  ModelCompareReport,
  EvalResult,
  EvalRun,
  Approval,
  ApprovalStatus,
  RejectReason,
  BookkeepingMeta,
  ManualEntry,
  Transaction,
  VatOverview,
  Briefing,
  BriefingSendReport,
  BackupInfo,
  CommandOutcome,
  CommandPlan,
  CommandProposal,
  Concept,
  UpdateInfo,
  ProxyStatus,
  SubtitleResult,
  SpeechStatus,
  DownloadProgress,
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
  Lesson,
  PinterestAccount,
  PinterestBoard,
  PinterestState,
  Playbook,
  TiktokAccount,
  TiktokState,
  SocialStats,
  AdAction,
  MeasureOverview,
  StopLossHit,
  GrowthOverview,
  GrowthPlanItem,
  GrowthProduct,
  GrowthProductInput,
  GrowthRun,
  Experiment,
  NewExperiment,
  TrendRadar,
  Podcast,
  NewUtmLink,
  AccountKind,
  LedgerEntry,
  NewJournal,
  ProfitLoss,
  BalanceSheet,
  LedgerCard,
  BankCheck,
  BankTx,
  BankImportReport,
  BankSummary,
  VatReturn,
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
  ProductCheck,
  Supplier,
  MarketingOverview,
  SeoIssue,
  ChannelResult,
  CheckResult,
  Edition,
  EditionOptions,
  EmergencyStop,
  FinanceOverview,
  FinanceReport,
  CashflowOverview,
  NewRecurringItem,
  RecurringItem,
  WhatIfInput,
  WhatIfResult,
  EventRule,
  EventRuleRun,
  NewEventRule,
  RuleEvalReport,
  CustomerRadarOverview,
  Invoice,
  LogEntry,
  NewInvoice,
  Notification,
  SignalCheckReport,
  Platform,
  RuntimeInfo,
  SecretName,
  SecretStatus,
  SavedPdf,
  AccountStatus,
  Settings,
  ShopInfo,
  SupportMessage,
  SupportState,
  ShopOrder,
  ShopProduct,
  ShopSummary,
  Task,
  LocalAdvice,
  Weergave,
  AuthOptions,
  SignUpResult,
  TeamTemplate,
  AgentProfile,
  OpenWork,
  OnboardingDraft,
  OnboardingState,
  TeamSuggestion,
  TeamPreset,
  AutomationIdea,
  OnboardingFinished,
  AriaTargets,
  AriaLaunchResult,
  AriaActionReport,
  AriaItem,
  AriaCloseResult,
  AriaPageRead,
  AriaFormResult,
  AriaCapability,
  Licenses,
  AriaWeather,
  AriaNews,
  AriaWebSearch,
  AriaWebResearch,
  AriaDocSummary,
  AiModelUsage,
  MemoryCount,
  AriaModelChoice,
  AriaAgentExperience,
  AriaHistoryItem,
  AriaDocRead,
  AriaPageState,
  AriaFoundFile,
  WebsiteResultaat,
  AriaHardwareReport,
  ArnetSourceStatus,
  ArnetCodeEditReport,
  ArnetCodeBackup,
  BoardEntry,
  StalledWork,
  AdAccountChoice,
  MetaTokenCheck,
  WorkToday,
  Transcript,
  VoiceWords,
  ElevenStats,
  ElevenUsage,
  OnlineSttUsage,
  BusinessOverview,
  RecheckReport,
  BolOffer,
  BolStatus,
  WooItem,
  WooStatus,
  AmazonItem,
  AmazonStatus,
  ShopRights,
  ConnectionCheckResult,
  ShopContext,
  EventConfig,
  Proof,
  EventRun,
  EventKind,
  SelfDoneSummary,
  EventMailWork,
  EventMailConcept,
  EventSuggestion,
  ConceptBundleResult,
  StockSyncConfig,
  StockDeductConfig,
  RestockSuggestion,
  StockSyncOutcome,
  StockSyncPlan,
  BusinessProposed,
  BusinessRule,
  ShopVariant,
  AgentWijziging,
  AgentWijzigingUitkomst,
  InstellingenOverzicht,
  InstellingWijziging,
  ShopifyRechtOpdracht,
  Inlog,
  NieuweInlog,
} from "./types";

export * from "./rules";
export { createMockBackend, mockEdition } from "./mock";

export interface Backend {
  /** Weergave-voorkeuren (B73): licht/donker, zijbalk, vastgepinde apps, blokken op Home. */
  weergaveGet(): Promise<Weergave>;
  weergaveSave(w: Weergave): Promise<Weergave>;
  getEdition(): Promise<Edition>;
  editionOptions(): Promise<EditionOptions>;
  editionChoose(id: string): Promise<Edition>;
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
  /** `withStats` (B350): ook de rechten om cijfers te lezen vragen (user.info.stats, video.list). */
  growthTiktokConnect(withStats?: boolean): Promise<TiktokAccount>;
  growthTiktokDisconnect(): Promise<void>;
  growthProposeTiktok(assetId: number, caption: string, privacy: "private" | "public"): Promise<GrowthPublication>;
  /** B350: bewaarde cijfers van TikTok en Instagram (alleen lezen). */
  growthSocialStats(): Promise<SocialStats>;
  /** B350: cijfers nu ophalen bij de gekoppelde kanalen (nooit iets plaatsen). */
  growthSocialStatsFetch(): Promise<SocialStats>;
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
  patchSettings(patch: Partial<Settings>): Promise<string[]>;
  secretStatus(): Promise<SecretStatus[]>;
  setSecret(name: SecretName, value: string): Promise<void>;
  deleteSecret(name: SecretName): Promise<void>;
  getEmergencyStop(): Promise<EmergencyStop>;
  setEmergencyStop(active: boolean, reason: string): Promise<EmergencyStop>;
  readLog(limit: number): Promise<LogEntry[]>;
  checkOllama(): Promise<CheckResult>;
  /** Betaalde of eigen AI: modellenlijst ophalen (kost niets). */
  checkAi(provider: AiProvider): Promise<CheckResult>;
  /** AI-koppeling (MCP): pad van deze app en de configuratie voor de Claude-app. */
  mcpInfo(): Promise<McpInfo>;
  /** "Test verbinding": ARNET start zichzelf als koppeling, zoals een AI-app dat doet. */
  mcpSelftest(): Promise<McpSelfTest>;
  /** Nieuwe toegangssleutel voor de online-variant; wordt één keer getoond. */
  mcpNewToken(): Promise<string>;
  /** Online koppeling (B121): Tailscale-tunnel status, aan/uit. */
  mcpTunnelStatus(): Promise<TunnelStatus>;
  mcpTunnelSet(on: boolean): Promise<TunnelStatus>;
  /** Inlogverzoeken van AI-apps, toestaan/weigeren, gekoppelde apps en intrekken. */
  mcpOauthPending(): Promise<McpPending[]>;
  mcpOauthDecide(id: string, allow: boolean): Promise<void>;
  mcpOauthClients(): Promise<McpOAuthClient[]>;
  mcpOauthRevoke(id: string): Promise<void>;
  /** AI Connect (B72): kostenmodus, Ollama, hardware en aanbevolen modellen. */
  aiconnectOverview(): Promise<AiConnectOverview>;
  arnetLlmModels(): Promise<ArnetLlmModel[]>;
  arnetLlmRuntimeStatus(): Promise<ArnetLlmRuntimeInfo>;
  arnetLlmPlan(): Promise<ArnetLlmPlan>;
  arnetLlmPreview(modelName: string, prompt: string): Promise<ArnetLlmPreview>;
  arnetLlmAgentPreview(agentId: string, modelName: string, prompt: string, acknowledged: boolean): Promise<ArnetLlmPreview>;
  /** Uses only the saved ARNET LLM agent/provider and runs no external actions. */
  arnetLlmAgentTask(agentId: string, prompt: string, acknowledged: boolean): Promise<string>;
  arnetLlmRuntimeInstall(acknowledged: boolean): Promise<ArnetLlmRuntimeInfo | null>;
  arnetLlmReleaseOpen(): Promise<void>;
  arnetLlmImport(expectedSha256: string, licenseAccepted: boolean): Promise<ArnetLlmModel | null>;
  /** Vaste lijst gratis modellen met "past op deze computer"; downloadt niets. */
  arnetLlmCatalog(): Promise<ArnetLlmCatalogEntry[]>;
  /** Eén catalogusmodel downloaden na een klik met licentiebevestiging (B76). */
  arnetLlmCatalogDownload(id: string, licenseAccepted: boolean): Promise<ArnetLlmModel>;
  arnetLlmCatalogProgress(): Promise<ArnetLlmCatalogProgress>;
  arnetLlmCatalogCancel(): Promise<void>;
  ollamaPull(name: string): Promise<void>;
  /** B346: Dunky-bestand kiezen, controleren en aan Ollama toevoegen; de naam in Ollama, null = niets gekozen. */
  dunkyToevoegen(): Promise<string | null>;
  ollamaPullProgress(): Promise<PullProgress[]>;
  ollamaDelete(name: string): Promise<void>;
  ollamaUnload(name: string): Promise<void>;
  ollamaBenchmark(name: string): Promise<Benchmark>;
  ollamaOpenDownload(): Promise<void>;
  /** ARNET Browser (B72): vensters met de systeem-WebView; websites hebben geen toegang tot ARNET. */
  browserOpen(input: string, isPrivate: boolean, profile: string): Promise<BrowserTab>;
  browserExternalOpen(input: string): Promise<string>;
  /** Downloads uit de ARNET Browser, nieuwste eerst (met voortgang). */
  browserDownloads(): Promise<BrowserDownload[]>;
  /** Klaar bestand openen, of (`folder`) de map waar het staat. */
  browserDownloadOpen(id: number, folder: boolean): Promise<void>;
  browserTabs(): Promise<BrowserTab[]>;
  browserGo(label: string, input: string): Promise<void>;
  browserAction(label: string, action: "terug" | "vooruit" | "herladen" | "omlaag" | "omhoog" | "voorgrond" | "sluiten"): Promise<void>;
  browserBookmarks(): Promise<Bookmark[]>;
  browserAddBookmark(title: string, url: string): Promise<Bookmark>;
  browserDeleteBookmark(id: number): Promise<void>;
  browserHistory(query: string): Promise<Visit[]>;
  browserClearHistory(): Promise<number>;
  browserWorkspaces(): Promise<BrowserWorkspace[]>;
  browserSaveWorkspace(name: string, urls: string[], agentId: string): Promise<BrowserWorkspace>;
  browserDeleteWorkspace(id: string): Promise<void>;
  browserOpenWorkspace(id: string): Promise<BrowserTab[]>;
  browserAsk(agentId: string, url: string, question: string): Promise<PageAnswer>;
  browserAssign(agentId: string, url: string, instruction: string): Promise<number>;
  /** Ingebouwde tabbladen op het Dashboard (B72). */
  browserEmbedOpen(input: string, bounds: EmbedBounds): Promise<BrowserTab>;
  browserEmbedTabs(): Promise<BrowserTab[]>;
  /** "ingebouwd" (Windows, macOS) of "venster" (Linux: eigen venster naast ARNET). */
  browserEmbedMode(): Promise<"ingebouwd" | "venster">;
  /** Label leeg = alles verbergen. */
  browserEmbedShow(label: string, bounds: EmbedBounds | null): Promise<void>;
  browserEmbedGo(label: string, input: string): Promise<void>;
  browserEmbedAction(label: string, action: "terug" | "vooruit" | "herladen" | "omlaag" | "omhoog" | "sluiten" | "venster"): Promise<void>;
  testSupabase(): Promise<CheckResult>;
  accountStatus(): Promise<AccountStatus>;
  accountSignIn(email: string, password: string): Promise<AccountStatus>;
  accountSignOut(): Promise<void>;
  /** ARIA-acties (B102): vaste doelen, mappen openen, officiële adressen, inlogcontrole, logboek. */
  ariaTargets(): Promise<AriaTargets>;
  ariaOpenFolder(id: string): Promise<string>;
  ariaDestination(id: string, sub: string | null): Promise<[string, string]>;
  ariaPageState(url: string): Promise<AriaPageState>;
  ariaCheck(niveau: "navigeren" | "lezen" | "opdrachten" | "beheren"): Promise<void>;
  ariaSearchFiles(query: string): Promise<AriaFoundFile[]>;
  ariaOpenFile(path: string, confirmed?: boolean): Promise<string>;
  /** B483: volledige toegang (tot ARNET afsluit). Alleen vanuit een eigen bericht of klik van de gebruiker. */
  ariaFullAccess(): Promise<boolean>;
  ariaSetFullAccess(on: boolean, source: string): Promise<boolean>;
  ariaOpenApp(id: string): Promise<string>;
  /** Geïnstalleerd programma starten en controleren (B123). */
  ariaLaunchApp(id: string): Promise<AriaLaunchResult>;
  /** Toestaan of intrekken dat ARIA dit programma mag starten. */
  ariaAllowApp(id: string, allow: boolean): Promise<string[]>;
  /** Computertoegang (B258): mappen vrijgeven kan alleen de gebruiker, hier. */
  computerOverview(): Promise<ComputerOverview>;
  computerGrant(path: string, schrijven: boolean): Promise<ComputerFolder[]>;
  computerRevoke(path: string): Promise<ComputerFolder[]>;
  /** Reservekopieën van wat agents wijzigden of verwijderden (B259), en één terugzetten. */
  computerProgram(id: string, allow: boolean): Promise<ComputerProgram[]>;
  /** Bediening met muis en toetsenbord aan/uit (B268); aanzetten kan alleen waar het echt werkt. */
  computerControl(on: boolean): Promise<ComputerOverview["control"]>;
  computerBackups(): Promise<ComputerBackup[]>;
  computerRestore(name: string): Promise<string>;
  /** Nieuwste bestanden van een soort in de bekende mappen (B124). */
  ariaLatestFiles(exts: string[], query: string, folder: string | null): Promise<AriaFoundFile[]>;
  /** Een gevonden bestand openen in een toegestaan programma, met controle (B124). */
  ariaOpenWith(appId: string, path: string): Promise<AriaLaunchResult>;
  /** B129: projectmap maken en bestanden erin kopiëren of verplaatsen (verplaatsen pas na bevestiging). */
  ariaOrganize(name: string, files: string[], mode: "copy" | "move", confirmed: boolean): Promise<AriaActionReport>;
  ariaUndoMove(items: AriaItem[]): Promise<AriaActionReport>;
  ariaRename(path: string, newName: string, confirmed: boolean): Promise<AriaActionReport>;
  /** Toegestaan programma netjes sluiten (na bevestiging) en controleren dat het weg is. */
  ariaCloseApp(id: string, confirmed: boolean): Promise<AriaCloseResult>;
  /** B130: venster van een toegestaan programma naar voren halen, met controle ("voorgrond", "doorgegeven", "draaide_niet", "toestemming", "niet_mogelijk"). */
  ariaFocusApp(id: string): Promise<AriaCloseResult>;
  /** B130: welke geïnstalleerde programma's nu draaien (alleen namen). */
  ariaRunningApps(): Promise<{ id: string; name: string; aliases: string[] }[]>;
  /** B131: de openbare versie van een webpagina lezen (titel, koppen, tekst, waarschuwingen). */
  ariaReadPage(url: string): Promise<AriaPageRead>;
  /** B412: logo van een site als data-adres (of null: dan een letter). */
  ariaFavicon(host: string): Promise<string | null>;
  /** B418: een afbeelding van internet (productfoto) als data-adres, of null. */
  ariaImage(url: string): Promise<string | null>;
  /** B132: een veld op de open pagina invullen en controleren (verstuurt nooit). */
  ariaFormFill(label: string, wanted: string, value: string): Promise<AriaFormResult>;
  /** B132: een formulier versturen, alleen met `confirmed`. */
  ariaFormSubmit(label: string, form: number, confirmed: boolean): Promise<AriaFormResult>;
  /** B133: wat ARIA met welke app kan (echte stand, geen sleutelwaarden). */
  ariaCapabilities(): Promise<AriaCapability[]>;
  /** B150: een koppeling intrekken (account en sleutels weg), vanuit één scherm. */
  ariaRevoke(id: string): Promise<void>;
  /** B144: licenties en vermeldingen van derden (ingebakken teksten). */
  licenses(): Promise<Licenses>;
  /** B148: AI-verbruik per model voor "vandaag" of "maand". */
  aiUsageByModel(periode: "vandaag" | "maand"): Promise<AiModelUsage[]>;
  /** B139: welk lokaal model "auto" laatst per agent koos en waarom. */
  ariaModelChoices(): Promise<AriaModelChoice[]>;
  /** B141: werkwijzen die goed werken en waarom taken mislukten, per agent. */
  ariaAgentExperience(agent: string): Promise<AriaAgentExperience>;
  /** B136: wat ARIA laatst deed (uit het actielogboek, nieuwste eerst). */
  ariaHistory(limit: number): Promise<AriaHistoryItem[]>;
  /** B135: een gevonden document lezen (tekst, PDF, Word, Excel, CSV; alleen bekende mappen). */
  ariaReadDocument(path: string): Promise<AriaDocRead>;
  /** B156: document samenvatten (question null) of een vraag erover beantwoorden, met ARIA's eigen model. */
  ariaSummarizeDocument(path: string, question: string | null): Promise<AriaDocSummary>;
  /** B156: weer (day 0 = vandaag, 1 = morgen); place leeg = plaats uit de instellingen. */
  ariaWeather(place: string, day: number): Promise<AriaWeather>;
  /** B156: laatste nieuws, topic "algemeen" of "tech". */
  ariaNews(topic: string): Promise<AriaNews>;
  /** B159: zoeken op internet (Brave met eigen sleutel, anders Wikipedia). */
  ariaWebSearch(query: string): Promise<AriaWebSearch>;
  /** B410: opzoeken zoals een chatassistent: zoeken en de beste pagina's op de achtergrond lezen (geen browser). */
  ariaWebResearch(query: string): Promise<AriaWebResearch>;
  /** Terugkijken en zoeken in eerdere gesprekken en uitkomsten (alleen lezen binnen ARNET). */
  ariaSearchConversations(query: string, excludeConversationId?: number | null, limit?: number): Promise<PastConversationHit[]>;
  /** B245: hardware-detectie voor ARIA. */
  ariaHardware(): Promise<AriaHardwareReport>;
  /** Programma's die ARIA mag bedienen (toegestaan en niet uitgesloten), als leesbare tekst. */
  ariaPrograms(): Promise<string>;
  /** B245: nieuw bestand aanmaken in een bekende map (nooit stilzwijgend overschrijven). */
  ariaCreateFile(folder: string, name: string, content: string, overwrite: boolean, confirmed: boolean): Promise<AriaActionReport>;
  /** B513: een website bouwen of klonen in een nieuwe map (na de klik op Bevestigen); de map hoort daarna bij het gesprek. */
  ariaWebsite(conversation: number | null, soort: "bouwen" | "klonen", naam: string, opdracht: string, url: string | null, paginas: number | null): Promise<WebsiteResultaat>;
  /** B245: vrij openbaar webadres controleren voor ARIA. */
  ariaOpenUrl(input: string): Promise<[string, string]>;
  /** B245: ArnetOS eigen broncode inspecteren, zoeken, lezen, direct aanpassen (met back-up) en terugzetten. */
  ariaArnetSourceStatus(): Promise<ArnetSourceStatus>;
  /** B456: broncodemap kiezen met het mapvenster (null = geannuleerd) of een gesleepte map instellen. */
  ariaArnetSourcePick(): Promise<ArnetSourceStatus | null>;
  ariaArnetSourceSet(path: string): Promise<ArnetSourceStatus>;
  ariaArnetSourceFiles(sub: string): Promise<string>;
  /** B382: met `from`/`to` een stuk van hooguit 300 regels (ook uit een groot bestand). */
  ariaArnetSourceRead(path: string, from?: number, to?: number): Promise<string>;
  ariaArnetSourceSearch(query: string): Promise<string>;
  ariaArnetSourceDiff(): Promise<string>;
  ariaArnetSourceEdit(path: string, oldText: string | null, newText: string, reason: string, confirmed: boolean): Promise<ArnetCodeEditReport>;
  ariaArnetSourceRestore(backupId: string): Promise<string>;
  ariaArnetSourceBackups(): Promise<ArnetCodeBackup[]>;
  ariaArnetSourceTest(target: "core" | "ui" | "tauri"): Promise<string>;
  /** B404: een terminalopdracht uitvoeren, alleen na de klik van de gebruiker op "Uitvoeren". */
  ariaTerminalRun(command: string, folder: string | null): Promise<string>;
  /** B546: de hele taak goedkeuren (`on`) of intrekken, voor één gesprek: daarna draait ARIA terminalopdrachten zelf. */
  ariaTerminalTask(conversation: number, on: boolean): Promise<void>;
  /** B546: mag ARIA deze opdracht nu zelf draaien? null = ja, anders de reden waarom hij op de knop wacht. */
  ariaTerminalSelfAllowed(conversation: number, command: string): Promise<string | null>;
  /** B546: ARIA draait de opdracht zelf onder de taakgoedkeuring (de kern controleert opnieuw). */
  ariaTerminalSelfRun(conversation: number, command: string, folder: string | null): Promise<string>;
  ariaLog(kind: "scherm" | "map" | "website" | "weergave" | "lezen" | "zoeken" | "bestand" | "app", target: string, outcome: "gelukt" | "geblokkeerd" | "mislukt" | "onbekend" | "inloggen", detail: string): Promise<void>;
  /** B100: welke aanmeldmethoden het ARNET-account (Supabase) echt aanbiedt. */
  accountOptions(): Promise<AuthOptions>;
  accountSignUp(email: string, password: string): Promise<SignUpResult>;
  accountResend(email: string): Promise<void>;
  accountRecover(email: string): Promise<void>;
  accountResetPassword(email: string, code: string, password: string): Promise<AccountStatus>;
  /** Inloggen met Apple, Google of GitHub via de systeembrowser (PKCE). */
  accountOauth(provider: "apple" | "google" | "github"): Promise<AccountStatus>;
  /** Mijn team (B100). */
  teamTemplates(): Promise<TeamTemplate[]>;
  teamAll(): Promise<Agent[]>;
  teamAdd(templateId: string, profile: AgentProfile): Promise<Agent>;
  teamUpdate(id: string, profile: AgentProfile): Promise<Agent>;
  teamSetStatus(id: string, status: "actief" | "gepauzeerd" | "gearchiveerd", transferTo: string | null): Promise<Agent>;
  teamDuplicate(id: string, name: string): Promise<Agent>;
  teamOpenWork(id: string): Promise<OpenWork>;
  /** Openingswizard (B100). */
  onboardingLoad(): Promise<OnboardingState>;
  onboardingSave(draft: OnboardingDraft): Promise<OnboardingState>;
  onboardingIdeas(kinds: string[], goals: string[]): Promise<{ suggestions: TeamSuggestion[]; presets: TeamPreset[] }>;
  onboardingAutomations(templates: string[]): Promise<AutomationIdea[]>;
  onboardingFinish(draft: OnboardingDraft): Promise<OnboardingFinished>;
  listAgents(): Promise<Agent[]>;
  setAgentLimits(agentId: string, autoLimitCents: number, hardLimitCents: number | null): Promise<Agent>;
  listPlatforms(): Promise<Platform[]>;
  workList(): Promise<WorkItem[]>;
  /** Werk dat stilstaat tot de gebruiker zelf iets doet (B296): geblokkeerd, en niet omdat het op ander werk wacht. */
  workNeedsUser(): Promise<WorkItem[]>;
  workSteps(id: number): Promise<WorkStep[]>;
  /** ARNET-modellen fase 3: werkverslag van één opdracht opslaan (afgeschermd, blijft op deze computer); geeft het pad. */
  workReportExport(id: number): Promise<string>;
  /** Brain Core fase 5: overzicht van de hele opdracht (tijd, tokens, kosten, modellen, stappen). Alleen lezen. */
  workOverview(id: number): Promise<WorkOverview>;
  /** Alle afgeronde opdrachten als trainingsbestand; alleen met toestemming bij Instellingen. [pad, aantal]. */
  workTrainingExport(): Promise<[string, number]>;
  /** Leerlogboek (B287): jouw oordeel over een afgeronde hoofdopdracht (1 = goed, -1 = niet goed) met korte toelichting. */
  workRate(id: number, rating: number, feedback: string): Promise<WorkRating>;
  workRating(id: number): Promise<WorkRating | null>;
  /** Leerbank (B290, B291): klaarzetten is alleen lokaal; versturen gebeurt alleen per bijdrage, op verzoek. */
  leerbankOverzicht(): Promise<LeerbankOverzicht>;
  /** Afgeronde opdrachten opschonen en klaarzetten. [klaar, afgekeurd door het filter]. */
  leerbankKlaarzetten(): Promise<[number, number]>;
  leerbankWeghouden(id: number): Promise<void>;
  /** Wist alles; wat verstuurd is eerst bij de leerbank. Faalt (met uitleg) als dat niet lukt. */
  leerbankWissen(): Promise<number>;
  /** Eén bijdrage versturen (ingelogd, toestemming aan). Hooguit één keer. */
  leerbankVersturen(id: number): Promise<void>;
  /** Een verstuurde bijdrage wissen bij de leerbank en hier. */
  leerbankIntrekken(id: number): Promise<void>;
  /** B230: echte duur per gereedschap (P50/P95). */
  toolLatency(): Promise<ToolLatency[]>;
  resourceMonitor(): Promise<ResourceMonitor>;
  /** B433 (Harness 2.0): echte duur per stap van de spraakketen (P50/P95). */
  speechLatency(): Promise<ToolLatency[]>;
  /** B433 (Harness 2.0): leg een spraakketen-meting vast in de kern (nooit gesproken tekst). */
  recordSpeechTiming(step: string, ms: number, ok: boolean): Promise<void>;
  /** B234: één register van al het gereedschap. */
  toolRegistry(): Promise<ToolEntry[]>;
  /** Ontwikkelactiviteit (B167): echte stappen, werkkopieën, downloads en vaardigheden. */
  devActivity(): Promise<DevActivity>;
  /** AI-codeerhulp (B180): overzicht en installeren (alleen na klik + bevestiging van de gebruiker). */
  codeerhulpOverzicht(): Promise<CodeerHulp[]>;
  codeerhulpInstalleren(id: string): Promise<string>;
  /** AI-proef (B189): proefproject met één fout en een opdracht voor de QA-agent. */
  aiProefStarten(): Promise<WorkItem>;
  /** Een vaardigheid uitzetten (B166); staat in het logboek. */
  skillDeactivate(naam: string): Promise<string>;
  /** B536: een geleerde onderzoeksaanpak van ARIA aanzetten (klik = goedkeuring). */
  skillActivate(naam: string): Promise<string>;
  /** Live Shell (B159): de laatste regels van wat ARNET doet, oudste eerst. */
  liveShell(limit: number): Promise<ShellLine[]>;
  /** Softwareregister (B161): alles wat ARNET kent, met de echte stand. Alleen lezen. */
  softwareRegistry(): Promise<SoftwareRegistry>;
  /** Universal Software Connector (B165): MCP-servers, tools en een recht per tool. */
  connectorsList(): Promise<ConnectorServer[]>;
  /** ARNET Server-pakket (B176): alleen op een knop van de gebruiker; installeren downloadt. */
  serverPackStatus(): Promise<ServerPackStatus>;
  serverPackStart(id: string): Promise<void>;
  serverPackStop(id: string): Promise<void>;
  serverPackRemove(id: string, data: boolean): Promise<void>;
  connectorAdd(server: NewConnector): Promise<ConnectorServer>;
  connectorDelete(id: number): Promise<void>;
  connectorRefresh(id: number): Promise<ConnectorServer>;
  connectorPermission(id: number, tool: string, permission: string): Promise<ConnectorServer>;
  /** Task Commander (B164/B245): plan voorstellen (AI, voert niets uit) of direct antwoord via de gedeelde wegwijzer. */
  commanderPropose(text: string): Promise<CommanderProposal>;
  commanderStart(plan: CommanderPlan): Promise<CommanderStarted>;
  skillsList(): Promise<CommanderSkill[]>;
  skillSave(skill: CommanderSkill): Promise<CommanderSkill>;
  skillDelete(id: number): Promise<void>;
  skillRun(id: number, values: Record<string, string>): Promise<WorkItem>;
  workflowsList(): Promise<CommanderWorkflow[]>;
  workflowSave(name: string, description: string, plan: CommanderPlan): Promise<CommanderWorkflow>;
  workflowDelete(id: string): Promise<void>;
  workflowStart(id: string, values: Record<string, string>): Promise<CommanderStarted>;
  workBoard(rootId: number): Promise<BoardEntry[]>;
  workStalled(): Promise<StalledWork[]>;
  /** Wat het team vandaag deed (B126). */
  workToday(): Promise<WorkToday>;
  workTools(): Promise<WorkTool[]>;
  workCreate(work: NewWork): Promise<WorkItem>;
  workCancel(id: number): Promise<WorkItem>;
  workRetry(id: number): Promise<WorkItem>;
  /** B508: het inlogvenster van een opdracht die op inloggen wacht naar voren halen. */
  workInlogvensterTonen(id: number): Promise<string>;
  /** Command Workspace (B92). */
  dashboardKpis(days: number): Promise<DashboardKpis>;
  todosList(): Promise<Todo[]>;
  todoAdd(title: string, due: string | null): Promise<Todo>;
  todoDone(id: number, done: boolean): Promise<Todo>;
  todoDelete(id: number): Promise<void>;
  filesList(): Promise<FilesOverview>;
  /** Een bestand in de ARNET-map openen (null = de map zelf). */
  filesOpen(path: string | null): Promise<void>;
  /** Een rapport of document van ARIA/agents opslaan in Documenten/ARNET/Rapporten. */
  filesSaveReport(title: string, content: string): Promise<FileEntry>;
  workspacesOverview(): Promise<WorkspaceOverview>;
  workspaceCreate(name: string, kinds: string[]): Promise<WorkspaceOverview>;
  workspaceChoose(id: string): Promise<WorkspaceOverview>;
  /** Achtergrond (B91): eerlijke stand en keuzes (icoon bij de klok, starten bij inloggen). */
  backgroundStatus(): Promise<BackgroundStatus>;
  backgroundSave(keuzes: BackgroundChoices): Promise<BackgroundStatus>;
  /** Planner (B89): geplande en terugkerende taken. */
  automationsList(): Promise<Automation[]>;
  automationRuns(id: number): Promise<AutomationRun[]>;
  automationCreate(automation: NewAutomation, requestKey?: string): Promise<Automation>;
  automationUpdate(id: number, automation: NewAutomation): Promise<Automation>;
  automationSetStatus(id: number, status: "actief" | "gepauzeerd" | "verwijderd"): Promise<void>;
  automationRunNow(id: number): Promise<AutomationRun>;
  /** De tijdzone van deze computer (IANA). */
  automationTimezone(): Promise<string>;
  /** B341: proactieve voorstellen voor terugkerende echte taken die nog niet geautomatiseerd zijn. */
  automationSuggestions(): Promise<WorkflowSuggestion[]>;
  automationSuggestionDismiss(key: string): Promise<void>;
  /** B341: voorkeuren per koppeling in het bestaande geheugen. */
  connectorPreferencesList(connector?: string | null): Promise<Memory[]>;
  connectorPreferenceSave(connector: string, title: string, content: string): Promise<Memory>;
  /** Meteen een ronde van de takenmotor draaien; geeft het aantal bewerkte werkstromen. */
  workRunNow(): Promise<number>;
  memoryList(agentId: string | null): Promise<Memory[]>;
  memoryAdd(memory: NewMemory): Promise<Memory>;
  memoryUpdate(id: number, memory: NewMemory): Promise<Memory>;
  memoryApprove(id: number): Promise<Memory>;
  /** ARNET-modellen fase 5: de bron van een regel is opnieuw nagekeken en de regel klopt nog (datum wordt vandaag). */
  memoryMarkChecked(id: number): Promise<Memory>;
  /** De meegeleverde startset regels als voorstel klaarzetten; telt pas mee na goedkeuring. [voorgesteld, overgeslagen]. */
  memoryProposeStartset(): Promise<[number, number]>;
  memoryDelete(id: number): Promise<void>;
  /** B151: kennis per agent, exporteren (Documenten/ARNET) en wissen per agent of alles. */
  memoryOverview(): Promise<MemoryCount[]>;
  memoryExport(agent: string | null): Promise<{ path: string; count: number }>;
  memoryWipe(agent: string | null): Promise<number>;
  evalOverview(agentId: string): Promise<EvalOverview>;
  /** `mode` "werkstroom" (fase A): de agent doet de opdracht echt met lees-gereedschap; `tools` moet hij gebruiken. */
  evalAddCase(agentId: string, name: string, prompt: string, expected: string, method: EvalMethod, mode?: EvalMode, tools?: string): Promise<EvalCase>;
  evalDeleteCase(id: number): Promise<void>;
  /** Startset testvragen voor een engineering-agent; geeft het aantal toegevoegde vragen. */
  evalAddStarter(agentId: string): Promise<number>;
  evalResults(runId: number): Promise<EvalResult[]>;
  /** Testronde met de opgeslagen instelling, of met een concept (`config`) dat nog niet is opgeslagen. */
  evalRun(agentId: string, config: AgentConfig | null): Promise<EvalRun>;
  /** B427: team-overzicht van alle agents, hun evaluatiescores en eventuele achteruitgangen (alleen lezen). */
  evalTeamOverview(): Promise<AgentEvalSummary[]>;
  /** B427: eerlijke A/B-vergelijking van het opgeslagen model van een agent tegen een ander model, zonder opslaan. */
  evalCompareModels(agentId: string, provider: string, model: string): Promise<ModelCompareReport>;
  improveOverview(agentId: string): Promise<ImproveOverview>;
  improveSetPolicy(agentId: string, mode: ImprovePolicy): Promise<string>;
  improvePropose(agentId: string): Promise<Improvement>;
  improveTest(id: number): Promise<Improvement>;
  improveActivate(id: number): Promise<Improvement>;
  improveReject(id: number): Promise<Improvement>;
  improveRollBack(id: number): Promise<Improvement>;
  /** Trainingsset (JSONL) uit geslaagde antwoorden; alleen bekijken, er wordt niets geüpload. */
  improveDataset(agentId: string): Promise<{ text: string; count: number }>;
  /** Creative Studio (B65). `refresh` = hardware opnieuw meten. */
  quickTasks(): Promise<QuickTask[]>;
  quickRun(taskId: string, values: Record<string, string>): Promise<QuickResult>;
  quickBenchmark(agentId: string): Promise<number>;
  contentMake(date: string, topic: string, audience: string, channels: string[]): Promise<ContentPost[]>;
  contentWeek(date: string): Promise<ContentPost[]>;
  contentWeeks(): Promise<string[]>;
  contentUpdate(id: number, text: string, hashtags: string[]): Promise<ContentPost>;
  contentStatus(id: number, status: "concept" | "gebruikt"): Promise<ContentPost>;
  contentDeleteWeek(week: string): Promise<number>;
  learnOverview(): Promise<LearnOverview>;
  learnAdd(source: NewLearnSource): Promise<LearnSource>;
  learnAnalyze(id: number): Promise<LearnLesson[]>;
  learnSetActive(id: number, active: boolean): Promise<LearnSource>;
  learnDelete(id: number): Promise<void>;
  learnLesson(id: number, approve: boolean): Promise<LearnLesson>;
  learnSkill(id: number): Promise<Improvement>;
  learnSetEnabled(on: boolean): Promise<LearnStatus>;
  learnEmbedModel(model: string): Promise<LearnStatus>;
  learnSearch(agentId: string, query: string): Promise<LearnHit[]>;
  learnExport(agentId: string): Promise<[string, string]>;
  learnPickFile(): Promise<string | null>;
  creativeOverview(refresh: boolean): Promise<CreativeOverview>;
  /** Alleen na een klik: motor ("motor", "") of model ("model", id) downloaden. */
  creativeDownload(kind: "motor" | "model", modelId: string): Promise<CreativeJob>;
  creativeModelRemove(modelId: string): Promise<number>;
  creativeCreate(kind: "afbeelding" | "video" | "opschalen", modelId: string, params: CreativeParams, projectId: number | null, sceneId: number | null): Promise<CreativeJob>;
  creativeMontage(params: CreativeMontage, projectId: number | null): Promise<CreativeJob>;
  creativeJobs(limit: number): Promise<CreativeJob[]>;
  creativeCancel(id: number): Promise<CreativeJob>;
  creativeAssets(limit: number): Promise<CreativeAsset[]>;
  /** Data-URL van een eigen resultaat (afbeelding of video). */
  creativePreview(path: string): Promise<string>;
  creativeOpen(path: string): Promise<void>;
  creativeOpenFolder(): Promise<void>;
  creativePickFile(kind: "afbeelding" | "muziek"): Promise<string | null>;
  creativeProjects(): Promise<CreativeProject[]>;
  creativeProjectCreate(name: string, brief: string): Promise<CreativeProject>;
  creativeProjectDelete(id: number): Promise<void>;
  creativeScenes(projectId: number): Promise<CreativeScene[]>;
  creativeScenesSave(projectId: number, scenes: CreativeScene[]): Promise<CreativeScene[]>;
  /** Creative Director: storyboard uit een idee of script (AI; er wordt niets gemaakt). */
  creativeStoryboard(projectId: number, script: string): Promise<CreativeScene[]>;
  creativeImprovePrompt(text: string): Promise<string>;
  creativePublication(about: string): Promise<CreativePublication>;
  finopsPolicy(): Promise<FinopsPolicy>;
  finopsPolicySave(policy: FinopsPolicy): Promise<FinopsPolicy>;
  finopsPending(): Promise<FinopsReservation[]>;
  finopsOpenrouterPrice(model: string): Promise<PublicPriceReference>;
  /** Openbare prijs en kenmerken van het model van een agent; een voorstel, nooit vanzelf toegepast. */
  agentModelReference(provider: string, model: string, eurPerUsd: number): Promise<ModelReference>;
  finopsReconcileCandidates(): Promise<FinopsReconcileCandidate[]>;
  finopsVerifyOpenrouter(reservationId: number): Promise<FinopsVerifiedReceipt>;
  finopsApproveEurConversion(reservationId: number, fxEurPerUsdPpm: number, fxSource: string): Promise<FinopsVerifiedReceipt>;
  finopsAccountSnapshots(): Promise<FinopsAccountCostSnapshot[]>;
  finopsCaptureAccountDay(provider: "openai" | "anthropic", utcDay: string): Promise<FinopsAccountCostCapture>;
  finopsIntegrityAudit(): Promise<FinopsAuditReport>;
  agentSettings(agentId: string): Promise<AgentSettingsBundle>;
  agentSettingsSave(agentId: string, config: AgentConfig, note: string): Promise<StoredAgentConfig>;
  agentSettingsRestore(agentId: string, version: number): Promise<StoredAgentConfig>;
  agentSettingsReset(agentId: string): Promise<StoredAgentConfig>;
  /** B211: het hele team in één overzicht (model, rechtenvoorkeuze, autonomie). */
  agentsOverview(): Promise<AgentLine[]>;
  agentPresets(agentId: string): Promise<AgentPresets>;
  /** Rechtenvoorkeuze voor één agent, of (agentId null) voor het hele team. Het geldrecht blijft zoals het was. */
  agentApplyPreset(agentId: string | null, preset: "aanbevolen" | "beperkt" | "ontwikkelaar"): Promise<AgentBulkResult>;
  /** B517: agent instellen vanuit de chat. Zonder `confirmed` alleen laten zien wat er verandert. */
  ariaAgentWijzigen(agent: string, change: AgentWijziging, confirmed: boolean): Promise<AgentWijzigingUitkomst>;
  /** B557: ARIA als cockpit voor alle instellingen. Voorstellen verandert niets; alleen bevestigen (de knop) schrijft. */
  ariaInstellingenTonen(onderwerp: string): Promise<InstellingenOverzicht>;
  ariaInstellingVoorstellen(sleutel: string, waarde: string, door: "ARIA" | "gebruiker"): Promise<InstellingWijziging>;
  ariaInstellingBevestigen(id: number): Promise<InstellingWijziging>;
  ariaInstellingAfwijzen(id: number): Promise<InstellingWijziging>;
  ariaInstellingenGeschiedenis(periode: string, filter: string | null): Promise<InstellingWijziging[]>;
  ariaInstellingTerugzetten(id: number, door: "ARIA" | "gebruiker"): Promise<InstellingWijziging>;
  /** B517 stap 3: opdracht om ontbrekende Shopify-rechten aan te zetten (maakt nog geen werk). */
  ariaShopifyRechtOpdracht(rechten: string[]): Promise<ShopifyRechtOpdracht>;
  /** B545: logins waarmee ARIA zelf inlogt. Geheimen gaan alleen de sleutelkluis in en komen nooit terug. */
  inlogLijst(): Promise<Inlog[]>;
  inlogOpslaan(inlog: NieuweInlog): Promise<Inlog>;
  inlogVerwijderen(id: string): Promise<void>;
  /** Eén model voor alle agents: iedereen volgt de AI uit Instellingen. Eigen keuzes blijven, tenzij replaceOverrides. */
  agentsUseDefaultModel(replaceOverrides: boolean): Promise<AgentBulkResult>;
  /** Agents met een AI die niet gekoppeld is, met het voorstel waar ze naartoe kunnen. Verandert niets. */
  agentsInvalidModels(): Promise<ModelReassignment[]>;
  /** Dat voorstel uitvoeren (elke wijziging is een versie, terug te zetten). */
  agentsRepairModels(): Promise<ModelReassignment[]>;
  /** Modelregister: wat ARNET nu van elke AI-aanbieder weet (geen netwerkverzoek). */
  aiRegisterOverview(): Promise<AiRegisterEntry[]>;
  /** Eén aanbieder echt controleren (gratis: alleen de lijst met modellen). */
  aiRegisterVerify(provider: string): Promise<AiRegisterEntry>;
  /** Eigen model voor één agent; provider "standaard" = terug naar het model uit Instellingen. */
  agentSetModel(agentId: string, provider: string, model: string): Promise<void>;
  agentSettingsExport(agentId: string): Promise<string>;
  agentSettingsImport(agentId: string, text: string): Promise<StoredAgentConfig>;
  /** Uitproberen zonder op te slaan; het AI-gebruik telt wel mee. */
  agentSettingsTest(agentId: string, config: AgentConfig, prompt: string): Promise<AgentTestResult>;
  setPlatformLimit(platform: string, hardLimitCents: number | null): Promise<void>;
  listTasks(limit: number): Promise<Task[]>;
  /** Opt-in lokale Ollama-analyse; nooit een betaalde provider. */
  businessReasoningPreview(taskId: number): Promise<AnalysisPreview>;
  localReasoning(taskId: number, consent: AnalysisPreview): Promise<LocalAdvice>;
  listApprovals(status: ApprovalStatus | null, limit: number): Promise<Approval[]>;
  /** Bij afwijzen optioneel een reden (ARIA leert van afwijzen); `note` alleen bij "anders" (max. 120 tekens). */
  /** `onlyStep`: bij werk op de computer alleen deze ene stap goedkeuren; anders geldt "ja" voor de hele opdracht. */
  decideApproval(id: number, approve: boolean, reason?: RejectReason | null, note?: string | null, onlyStep?: boolean): Promise<Approval>;
  /** ARIA kijkt concepten na: de verbeterde versie in het concept zetten (keurt niet goed, verstuurt niets). */
  conceptUseImproved(id: number): Promise<Approval>;
  /** ARIA kijkt concepten na: terug naar het oorspronkelijke concept. */
  conceptRestoreOriginal(id: number): Promise<Approval>;
  runtimeStatus(): Promise<RuntimeInfo>;
  latestBriefing(): Promise<Briefing | null>;
  briefingRefreshNow(): Promise<Briefing>;
  briefingSendNow(): Promise<BriefingSendReport>;
  clearDemo(): Promise<void>;
  shopifyTest(): Promise<ShopInfo>;
  shopifySyncNow(): Promise<ShopSummary>;
  shopifySummary(): Promise<ShopSummary>;
  shopifyProducts(): Promise<ShopProduct[]>;
  /** Productafbeelding ophalen als data:image/... URL (eigen lokale foto of gecachete winkelfoto). */
  shopProductImage(productKey: string, remoteUrl?: string | null): Promise<string | null>;
  /** Eigen productafbeelding kiezen vanaf deze computer (PNG, JPG, WebP of GIF). */
  shopProductImagePick(productKey: string): Promise<string | null>;
  /** Eigen lokale productafbeelding verwijderen (valt terug op winkelfoto als die er is). */
  shopProductImageRemove(productKey: string): Promise<void>;
  shopifyOrders(limit: number): Promise<ShopOrder[]>;
  /** Business Action Orchestrator (B204). */
  businessOverview(): Promise<BusinessOverview>;
  businessRuleSet(rule: BusinessRule): Promise<BusinessRule>;
  businessPause(paused: boolean): Promise<void>;
  /** B415: alleen-lezen nacontrole van winkelacties uit de afgelopen 24 uur (herhaalt nooit een wijziging). */
  businessRecheckNow(): Promise<RecheckReport>;
  shopifyVariants(): Promise<ShopVariant[]>;
  /** kind: prijs | voorraad | status (value: "26,95" | "8" | "ACTIVE"/"DRAFT"). */
  shopifyChange(kind: "prijs" | "voorraad" | "status", variant: string, value: string): Promise<BusinessProposed>;
  /** bol.com (B206). */
  bolStatus(): Promise<BolStatus>;
  bolSyncNow(): Promise<BolStatus>;
  bolOffers(): Promise<BolOffer[]>;
  bolChange(kind: "prijs" | "voorraad", offer: string, value: string): Promise<BusinessProposed>;
  /** WooCommerce (B207). value bij status: "publish" of "draft". */
  wooStatus(): Promise<WooStatus>;
  wooSyncNow(): Promise<WooStatus>;
  wooItems(): Promise<WooItem[]>;
  wooChange(kind: "prijs" | "voorraad" | "status", item: string, value: string): Promise<BusinessProposed>;
  /** Amazon (B312). */
  amazonStatus(): Promise<AmazonStatus>;
  amazonSyncNow(): Promise<AmazonStatus>;
  amazonItems(): Promise<AmazonItem[]>;
  amazonChange(kind: "prijs" | "voorraad", sku: string, value: string): Promise<BusinessProposed>;
  /** Proefwijziging met de echte winkel (B351): voorraad +1, controleren, terugzetten. */
  proofStatus(): Promise<Proof>;
  proofStart(variant: string): Promise<BusinessProposed>;
  proofRevert(): Promise<BusinessProposed>;
  proofProduct(): Promise<AppAction>;
  /** Gebeurtenis (B331): bij lage voorraad vanzelf het team inzetten. */
  eventConfig(): Promise<EventConfig>;
  eventConfigSet(enabled: boolean, maxPerDay: number): Promise<EventConfig>;
  eventRuns(): Promise<EventRun[]>;
  eventKinds(): Promise<EventKind[]>;
  eventKindSet(kind: string, enabled: boolean, maxPerDay: number): Promise<EventKind>;
  selfDoneToday(): Promise<SelfDoneSummary>;
  /** B355: afgerond gebeurteniswerk als mail klaarzetten (kaart bij Goedkeuringen; er wordt niets verstuurd). */
  eventMailWork(): Promise<EventMailWork[]>;
  eventMailConcept(workId: number): Promise<EventMailConcept>;
  eventMailPropose(workId: number, app: string, to: string, subject: string, body: string): Promise<AppAction>;
  /** B407: proactieve voorstellen voor gebeurtenissen die nu uit staan (op basis van echte gegevens). */
  eventSuggestions(): Promise<EventSuggestion[]>;
  /** B407: alle klare mailconcepten uit gebeurtenissen in één keer bij Goedkeuringen zetten (verstuurt nooit iets). */
  eventMailProposeBundle(app?: string | null): Promise<ConceptBundleResult>;
  /** Bedrijfscontext per winkel (B322): vers uitgerekend, schrijft niets. */
  shopContext(): Promise<ShopContext>;
  /** Rechten per winkel (B321). */
  shopRights(): Promise<ShopRights[]>;
  shopRightsCheck(): Promise<ShopRights[]>;
  /** B414: alle koppelingen nu alleen-lezen controleren (AI, winkels, Meta Ads, Notion, Google, Microsoft). */
  connectionsCheckNow(): Promise<ConnectionCheckResult[]>;
  /** Aanvulvoorstel (B222): alleen advies. */
  restockSuggestions(): Promise<RestockSuggestion[]>;
  /** Voorraad gelijk houden (B212). */
  stockSyncGet(): Promise<StockSyncConfig>;
  stockSyncSet(enabled: boolean, master: string): Promise<StockSyncConfig>;
  stockSyncPlan(master: string): Promise<StockSyncPlan>;
  /** B349: verkopen in andere winkels ook van de leidende voorraad afhalen (optie, standaard uit). */
  stockDeductGet(): Promise<StockDeductConfig>;
  stockDeductSet(enabled: boolean): Promise<StockDeductConfig>;
  stockSyncRun(master: string): Promise<StockSyncOutcome>;
  listNotifications(limit: number): Promise<Notification[]>;
  sendTestNotification(): Promise<ChannelResult[]>;
  notificationsCheckNow(): Promise<SignalCheckReport>;
  financeOverview(): Promise<FinanceOverview>;
  financeSetCost(productId: string, costCents: number | null): Promise<void>;
  financeLatestReport(): Promise<FinanceReport | null>;
  cashflowOverview(horizonDays: number): Promise<CashflowOverview>;
  cashflowSimulate(input: WhatIfInput): Promise<WhatIfResult>;
  cashflowCreateRecurring(item: NewRecurringItem): Promise<RecurringItem>;
  cashflowToggleRecurring(id: number, active: boolean): Promise<RecurringItem>;
  cashflowDeleteRecurring(id: number): Promise<void>;
  eventRulesList(): Promise<EventRule[]>;
  eventRulesRuns(limit?: number): Promise<EventRuleRun[]>;
  eventRuleCreate(rule: NewEventRule): Promise<EventRule>;
  eventRuleToggle(id: number, active: boolean): Promise<EventRule>;
  eventRuleDelete(id: number): Promise<void>;
  eventRulesEvaluate(): Promise<RuleEvalReport>;
  customerRfmOverview(): Promise<CustomerRadarOverview>;
  customerRfmPropose(customerName: string, segment: string, note?: string): Promise<Approval>;
  competitorList(): Promise<CompetitorWatch[]>;
  competitorCreate(watch: NewCompetitorWatch): Promise<CompetitorWatch>;
  competitorDelete(id: number): Promise<void>;
  competitorCheck(id: number): Promise<CompetitorWatch>;
  competitorSnapshots(watchId: number, limit?: number): Promise<CompetitorSnapshot[]>;
  competitorPropose(id: number, note?: string): Promise<Approval>;
  reminderChainOverview(): Promise<ReminderChainOverview>;
  reminderChainPropose(invoiceId: number, stage: number): Promise<Approval>;
  ceoScorecardGet(): Promise<CeoScorecard>;
  ceoScorecardNotify(): Promise<CeoScorecard>;
  retainersList(): Promise<Retainer[]>;
  retainerCreate(retainer: NewRetainer): Promise<Retainer>;
  retainerToggle(id: number, active: boolean): Promise<Retainer>;
  retainerDelete(id: number): Promise<void>;
  retainerGenerateNow(id: number): Promise<[Retainer, Invoice]>;
  retainersGenerateDue(): Promise<number>;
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
  invoicePreview(id: number): Promise<SavedPdf>;
  smtpTest(): Promise<string>;
  supportList(): Promise<SupportMessage[]>;
  supportStatus(): Promise<SupportState>;
  supportCheckNow(): Promise<number>;
  supportSaveDraft(id: number, text: string): Promise<void>;
  supportIgnore(id: number): Promise<void>;
  /** Onzeker verstuurd (B93): de gebruiker heeft gekeken of het antwoord is aangekomen. */
  supportResolveUncertain(id: number, sent: boolean): Promise<SupportMessage>;
  supportRequestReply(id: number, text: string): Promise<Approval>;
  marketingOverview(): Promise<MarketingOverview>;
  marketingSeo(): Promise<SeoIssue[]>;
  /** Meta (B128): accounts bij de sleutel, en de sleutel controleren (alleen lezen). */
  marketingAccounts(): Promise<AdAccountChoice[]>;
  marketingCheckToken(): Promise<MetaTokenCheck>;
  marketingSyncNow(): Promise<MarketingOverview>;
  marketingConcept(productId: string, kind: "social" | "email"): Promise<Concept>;
  proxyStatus(): Promise<ProxyStatus>;
  updateCheck(): Promise<UpdateInfo>;
  /** Downloadt, controleert de handtekening, installeert en herstart de app. */
  updateInstall(): Promise<void>;
  commandInterpret(text: string): Promise<CommandProposal>;
  /** Assistent (B80): een bericht in een (nieuw) gesprek; zet zo nodig het team aan het werk. */
  /** `agent`: "aria" (met het team) of één agent (B82). */
  /** `onText` (optioneel, B90): de tot nu toe zichtbare tekst terwijl het model nog schrijft. */
  /**
   * Seintje zodra de database wijzigt (B166), ook door de agent-runtime in een ander proces.
   * Voor schermen die meteen moeten bijwerken (neuraal web); gewoon peilen blijft de terugval.
   * Geeft een functie terug om af te melden.
   */
  onDataChange(fn: () => void): () => void;
  assistantAsk(
    agent: string,
    conversationId: number | null,
    text: string,
    onText?: (text: string) => void,
    attachments?: number[],
    turn?: number,
    onStage?: (kind: string, detail: string) => void,
  ): Promise<AssistantView>;
  /** Een lopend antwoord stoppen (B263); `turn` is het beurtnummer dat met `assistantAsk` meeging. */
  assistantStop(turn: number): Promise<void>;
  /**
   * B311: een opdracht die ARIA in het scherm uitvoerde, met de uitkomst, in het gesprek bewaren (de AI krijgt
   * die mee bij een vervolgvraag). `command` = `null` als de AI de opdracht zelf aanvroeg. `null` als gesprek = nieuw gesprek.
   */
  assistantRecordAction(agent: string, conversationId: number | null, command: string | null, outcome: string): Promise<AssistantView>;
  /** Eigen AI-model voor één sessie (B263); `provider` leeg = weer het model van de agent. */
  assistantSetModel(id: number, provider: string, model: string): Promise<AssistantConversation>;
  /** B420: een nieuwe lokale sessie met ARIA, in een bestaande map (`map`) of een nieuwe map onder Documenten/ARNET Werk (`nieuw`). */
  assistantNewLocal(map: string | null, nieuw: string | null): Promise<AssistantView>;
  /** B420: een werkmap aan een ARIA-sessie koppelen (leeg = loskoppelen). */
  assistantSetWerkmap(id: number, map: string): Promise<AssistantConversation>;
  /** B420: waar nieuwe werkmappen komen. */
  werkmapBasis(): Promise<string>;
  /** B514: de status van alle sessies (stipjes in de linkerkolom). */
  sessieStatussen(): Promise<SessieStatus[]>;
  /** B514: het scherm meldt wat het voor een sessie doet: nog stappen uitvoeren (`bezig`), wachten op een klik (`wacht`, leeg = niet). */
  sessieMelden(id: number, bezig: boolean, wacht: string): Promise<SessieStatus>;
  /** B514: de sessie staat open: het nieuwe antwoord is gelezen. */
  sessieGelezen(id: number): Promise<SessieStatus>;
  /** B514: het gedeelde sessiegeheugen van de andere sessies (zonder `behalve`). */
  sessieGeheugenOverzicht(behalve: number | null): Promise<SessieGeheugen[]>;
  /** B514: het verloop van een andere sessie lezen (alleen lezen; tekst voor ARIA, nooit een opdracht). */
  sessieLezen(id: number, eigen: number | null): Promise<string>;
  /** B420: een map kiezen met het systeemvenster (`null` = geannuleerd). */
  werkmapKiezen(): Promise<string | null>;
  /** B420: de werkmap van een sessie openen in Verkenner/Finder. */
  werkmapOpenen(conversation: number): Promise<void>;
  werkmapBekijken(conversation: number, sub: string): Promise<string>;
  werkmapLezen(conversation: number, path: string, from: number, to: number): Promise<string>;
  werkmapZoeken(conversation: number, query: string): Promise<string>;
  werkmapWijzigen(conversation: number, path: string, oldText: string | null, newText: string, reason: string, confirmed: boolean): Promise<ArnetCodeEditReport>;
  werkmapTerugzetten(conversation: number, backupId: string): Promise<string>;
  /** Bijlage klaarzetten (B263): de kern leest de tekst (tekst, PDF, Word, Excel, CSV); `data` is base64. */
  assistantAttach(name: string, data: string): Promise<AssistantAttachment>;
  assistantConversations(agent?: string): Promise<AssistantConversation[]>;
  assistantView(id: number): Promise<AssistantView>;
  assistantDelete(id: number): Promise<void>;
  /** Sessies (B263): zoeken op titel en berichttekst, gewone of gearchiveerde; vastgepind eerst. */
  assistantSearch(agent: string | null, query: string, archived: boolean): Promise<AssistantConversation[]>;
  assistantRename(id: number, title: string): Promise<AssistantConversation>;
  assistantSetPinned(id: number, pinned: boolean): Promise<AssistantConversation>;
  assistantSetArchived(id: number, archived: boolean): Promise<AssistantConversation>;
  assistantDuplicate(id: number): Promise<AssistantView>;
  /** Terug naar een eigen bericht: dat bericht en alles erna weg; geeft de tekst terug om opnieuw te sturen. */
  assistantRewind(id: number, messageId: number): Promise<string>;
  /** FastPath fase 2: overzicht van een sessie; null = sessiegeheugen staat uit. */
  sessieOverzicht(id: number): Promise<SessieOverzicht | null>;
  sessieVerwijzingen(id: number, verwijzingen: SessieVerwijzingen): Promise<void>;
  antwoordcacheLegen(): Promise<number>;
  commandExecute(plan: CommandPlan): Promise<CommandOutcome>;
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
  /** Spraak (B83): status, downloads na een klik, omzetten en voorlezen (alles op deze computer). */
  voiceStatus(): Promise<SpeechStatus>;
  voiceInstallStt(model: string): Promise<void>;
  voiceInstallEngine(): Promise<void>;
  voiceInstallVoice(id: string): Promise<void>;
  /** Eigen Piper-stem (.onnx + .onnx.json, bijv. van piperhub.org of Hugging Face) installeren. */
  voiceInstallCustom(id: string, onnxUrl: string, jsonUrl?: string): Promise<VoiceInfo>;
  /** B224: echte voortgang van lopende spraakdownloads. */
  voiceDownloadProgress(): Promise<DownloadProgress[]>;
  voiceRemoveVoice(id: string): Promise<void>;
  /** WAV 16 kHz mono als base64 → tekst. */
  voiceTranscribe(audio: string, lang: string): Promise<string>;
  /** ElevenLabs (B177): één zin, geluid in stukjes (PCM 16 bit, base64). Alleen na keuze + bevestiging. */
  voiceSpeakStream(text: string, lang: string, speed: number, onAudio: (b64: string) => void, voice?: VoiceOpts | null): Promise<ElevenStats>;
  /** Voice Library (B178). Voice Design kost tegoed: alleen met confirm = true na de kostenmelding. */
  voiceLibrary(): Promise<VoiceLibraryOverview>;
  voiceDesign(profile: string, text: string, confirm: boolean): Promise<DesignPreview[]>;
  voiceDesignSave(profile: string, generatedVoiceId: string): Promise<string>;
  voiceSpeakCancel(): Promise<void>;
  elevenlabsUsage(): Promise<ElevenUsage>;
  /** Zoals voiceTranscribe, met model, motor en rekentijd voor de stemdiagnose (B177). */
  /** `localOnly` (B388): nooit online, ook als online herkenning aan staat (Hey ARIA, meeschrijfstukken). */
  voiceTranscribeTimed(audio: string, lang: string, localOnly?: boolean): Promise<Transcript>;
  /** Verbruik van online spraakherkenning (OpenAI) deze maand (B388). */
  voiceOnlineUsage(): Promise<OnlineSttUsage>;
  /** Eigen woorden voor de spraakherkenning (B371). */
  voiceWords(): Promise<VoiceWords>;
  voiceWordsAdd(word: string): Promise<VoiceWords>;
  voiceWordsRemove(word: string): Promise<VoiceWords>;
  voiceWordsOptions(whisperHint: boolean, relaties: boolean): Promise<VoiceWords>;
  /** Meeschrijven met Kroko NL (B375): nieuwe opname, stuk opname (WAV, base64) → tussentekst, einde (stream vrijgeven zonder te rekenen; geeft "" terug). */
  voiceLiveBegin(): Promise<void>;
  voiceLivePush(audio: string): Promise<string>;
  voiceLiveEnd(): Promise<string>;
  /** Onderbreken op spraakdetectie (B377): ARIA begint te praten, stuk microfoongeluid (WAV, base64) → praat er iemand, klaar. */
  voiceBargeBegin(): Promise<void>;
  voiceBargePush(audio: string): Promise<boolean>;
  voiceBargeEnd(): Promise<void>;
  /** Tekst → WAV als base64. */
  voiceSpeak(text: string, voice: string, speed: number): Promise<string>;
  /** Voice-over als WAV bewaren in de ARNET-videomap; geeft het pad. */
  voiceSave(text: string, voice: string, speed: number): Promise<string>;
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
  /** Gratis offline ARNET Brain publieke kennis doorzoeken. */
  brainSearch(query: string, language?: "nl" | "en"): Promise<PublicKnowledgeHit[]>;
  /** Offline bronfragment bij vraag; null als er geen sterk passend item is. */
  brainAnswer(question: string, language?: "nl" | "en"): Promise<PublicKnowledgeHit | null>;
  /** V65: vaste openbare oefenvragen; geen netwerk, tegoed of privégeheugen. */
  brainPractice(language?: "nl" | "en", category?: string): Promise<PublicPracticeQuestion[]>;
  /** Bronnen zoeken in OpenAlex, Crossref en arXiv (K7, alleen lezen). */
  researchSearch(query: string, origins: string[]): Promise<ResearchResult>;
  researchAnswer(question: string, sources: ResearchSource[]): Promise<ResearchAnswer>;
  researchCards(text: string): Promise<FlashCard[]>;
  researchSaveBibtex(sources: ResearchSource[]): Promise<Made>;
  researchSaveAnki(cards: FlashCard[]): Promise<Made>;
  /** App-koppelingen (B71). Lezen mag; alles naar buiten wordt een voorstel met goedkeuring. */
  appsOverview(): Promise<AppsOverview>;
  appsConnect(app: string): Promise<AppAccount>;
  appsDisconnect(app: string): Promise<void>;
  appsInbox(): Promise<Listed<MailItem>>;
  appsMailDraft(mail: MailItem, instruction: string): Promise<string>;
  appsMailSummary(mails: MailItem[]): Promise<string>;
  appsProposeMail(app: string, to: string, subject: string, body: string, reply: MailItem | null): Promise<AppAction>;
  appsAgenda(days: number): Promise<Listed<EventItem>>;
  appsProposeEvent(app: string, title: string, start: string, end: string, location: string, description: string): Promise<AppAction>;
  appsFiles(app: string, query: string): Promise<FileItem[]>;
  appsImportFile(app: string, id: string, scope: string, agents: string[]): Promise<LearnSource>;
  appsNotionSearch(query: string): Promise<NotionPage[]>;
  appsNotionImport(id: string, scope: string, agents: string[]): Promise<LearnSource>;
  appsNotionPropose(parent: string, parentTitle: string, title: string, text: string): Promise<AppAction>;
  /** B202: product als concept in Shopify voorstellen (pas na goedkeuring, niet zichtbaar voor klanten). */
  shopifyProductPropose(title: string, description: string, price: string, images: string[], tags: string[]): Promise<AppAction>;
  appsMetaPropose(network: string, text: string, imageFile: string, imageUrl: string, when: string): Promise<AppAction>;
  appsWebhookSet(slot: number, name: string, url: string): Promise<AppWebhook>;
  appsWebhookDelete(slot: number): Promise<void>;
  appsWebhookPropose(slot: number, message: string): Promise<AppAction>;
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
  quotePdf(id: number): Promise<SavedPdf>;
  /** Exposure module (Fase 1 & 2): open-source tools, campagnes, assets en deal-calculator */
  exposureToolsStatus(postizUrl?: string | null): Promise<ExposureToolsReport>;
  exposureInstallTools(packages: string[]): Promise<ExposureToolsReport>;
  exposureFetchMediaMetadata(url: string): Promise<ExposureMediaMetadata>;
  exposureStartSearxng(): Promise<string>;
  exposureListCampaigns(): Promise<ExposureCampaign[]>;
  exposureSaveCampaign(id: number | null, input: ExposureCampaignInput): Promise<ExposureCampaign>;
  exposureDeleteCampaign(id: number): Promise<void>;
  exposureCampaignOverview(id: number): Promise<ExposureCampaignOverview>;
  exposureRegenerateMediaKit(id: number): Promise<ExposureCampaign>;
  exposureAddAsset(campaignId: number, input: ExposureAssetInput): Promise<ExposureAsset>;
  exposureDeleteAsset(assetId: number): Promise<void>;
  exposureCalculateDeal(input: ExposureDealCalcInput): Promise<ExposureDealCalcResult>;
  exposurePickMediaFile(kind: "video" | "image"): Promise<string | null>;
  /** Exposure Fase 3: Discovery, Outreach, Deals & Clip-Verificatie */
  exposureDiscoverProspects(req: ExposureDiscoverRequest): Promise<ExposureDiscoverReport>;
  exposureListProspects(campaignId: number, platform?: string | null, status?: string | null): Promise<ExposureProspect[]>;
  exposureAddProspect(campaignId: number, input: ExposureNewProspectInput): Promise<ExposureProspect>;
  exposureEnrichProspect(prospectId: number): Promise<ExposureProspect>;
  exposureUpdateProspectStatus(prospectId: number, status: string): Promise<ExposureProspect>;
  exposureDeleteProspect(prospectId: number): Promise<void>;
  exposureSyncProspectRelation(prospectId: number): Promise<ExposureProspect>;
  exposureExportProspectsCsv(campaignId: number): Promise<string>;
  exposureListOutreach(campaignId: number): Promise<ExposureOutreach[]>;
  exposureOutreachTodayCount(campaignId: number): Promise<number>;
  exposureDraftBatchOutreach(input: ExposureDraftBatchInput): Promise<ExposureDraftBatchResult>;
  exposureUpdateOutreachDraft(outreachId: number, subject: string, body: string): Promise<ExposureOutreach>;
  exposureProposeOutreachSend(outreachId: number, dailyLimit?: number | null): Promise<ExposureOutreach>;
  exposureMarkOutreachSent(outreachId: number): Promise<ExposureOutreach>;
  exposureRecordOutreachReply(outreachId: number, input: ExposureOutreachReplyInput): Promise<ExposureOutreach>;
  exposureDueFollowups(campaignId: number): Promise<ExposureOutreach[]>;
  exposureCreateFollowupDraft(outreachId: number): Promise<ExposureOutreach>;
  exposureListDeals(campaignId: number): Promise<ExposureDeal[]>;
  exposureCreateDeal(campaignId: number, input: ExposureNewDealInput): Promise<ExposureDeal>;
  exposureProposeDealApproval(dealId: number): Promise<ExposureDeal>;
  exposureUpdateDealStatus(dealId: number, status: string): Promise<ExposureDeal>;
  exposureVerifyClip(dealId: number, input: ExposureVerifyClipInput): Promise<ExposureClipVerification>;
  exposureListVerifications(dealId: number): Promise<ExposureClipVerification[]>;
  /** Exposure Fase 4: Eigen Social Publicatie & Zelfstandige Content-Fabriek */
  exposureOwnChannels(postizUrl?: string | null): Promise<ExposureOwnChannelStatus[]>;
  exposureListPublications(campaignId: number): Promise<ExposurePublication[]>;
  exposureCreatePublication(campaignId: number, input: ExposureNewPublicationInput): Promise<ExposurePublication>;
  exposureUpdatePublication(pubId: number, title: string, description: string, hashtags: string[], scheduledAt?: string | null): Promise<ExposurePublication>;
  exposureProposePublication(pubId: number): Promise<ExposurePublication>;
  exposureDeletePublication(pubId: number): Promise<void>;
  exposureGenerateContentPack(campaignId: number, extraNotes: string): Promise<ExposurePublication[]>;
  exposureGenerateMultiHookPack(campaignId: number, platform: string, extraNotes: string): Promise<ExposurePublication[]>;
  exposureBuildVerticalClip(campaignId: number, input: ExposureClipBuildInput): Promise<ExposureClipBuildResult>;
  exposureExportManualPack(pubId: number): Promise<ExposureManualExportPack>;
  /** Exposure Fase 5: Groot Exposure-Plan & Autonome Uitvoering */
  exposureListPlans(campaignId: number): Promise<ExposurePlan[]>;
  exposureGetPlan(planId: number): Promise<ExposurePlanDetail>;
  exposureGeneratePlan(campaignId: number, horizonDays: number): Promise<ExposurePlanDetail>;
  exposureQuickLaunch(input: ExposureQuickLaunchInput): Promise<ExposureQuickLaunchResult>;
  exposureApprovePlan(planId: number): Promise<ExposurePlanDetail>;
  exposureSetPlanStatus(planId: number, status: string): Promise<ExposurePlanDetail>;
  exposureExecutePlanStep(stepId: number): Promise<ExposurePlanStep>;
  exposureRunPlanTick(planId: number): Promise<ExposurePlanTickResult>;
}

// Eén databasewachter voor de hele app (B166); start pas bij de eerste aanmelder.
const dataListeners = new Set<() => void>();
let dataWatchStarted = false;
function onTauriDataChange(fn: () => void): () => void {
  dataListeners.add(fn);
  if (!dataWatchStarted) {
    dataWatchStarted = true;
    const channel = new Channel<number>();
    channel.onmessage = () => {
      for (const l of [...dataListeners]) l();
    };
    // Lukt het niet (bijv. nog geen database), dan peilen de schermen gewoon zelf verder.
    invoke("db_watch", { onChange: channel }).catch(() => {
      dataWatchStarted = false;
    });
  }
  return () => {
    dataListeners.delete(fn);
  };
}

export const tauriBackend: Backend = {
  onDataChange: onTauriDataChange,
  weergaveGet: () => invoke("weergave_get"),
  weergaveSave: (weergave) => invoke("weergave_save", { weergave }),
  getEdition: () => invoke("get_edition"),
  editionOptions: () => invoke("edition_options"),
  editionChoose: (id) => invoke("edition_choose", { id }),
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
  growthTiktokConnect: (withStats) => invoke("growth_tiktok_connect", { withStats: !!withStats }),
  growthTiktokDisconnect: () => invoke("growth_tiktok_disconnect"),
  growthProposeTiktok: (assetId, caption, privacy) => invoke("growth_propose_tiktok", { assetId, caption, privacy }),
  growthSocialStats: () => invoke("growth_social_stats"),
  growthSocialStatsFetch: () => invoke("growth_social_stats_fetch"),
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
  patchSettings: (patch) => {
    if (patch.revision === undefined) return Promise.reject("Laad de instellingen opnieuw voordat je wijzigingen opslaat.");
    return invoke("patch_settings", { patch });
  },
  secretStatus: () => invoke("secret_status"),
  setSecret: (name, value) => invoke<void>("set_secret", { name, value }).then(announceSecretsChanged),
  deleteSecret: (name) => invoke<void>("delete_secret", { name }).then(announceSecretsChanged),
  getEmergencyStop: () => invoke("get_emergency_stop"),
  setEmergencyStop: (active, reason) => invoke("set_emergency_stop", { active, reason }),
  readLog: (limit) => invoke("read_log", { limit }),
  checkOllama: () => invoke("check_ollama"),
  checkAi: (provider) => invoke("check_ai", { provider }),
  mcpInfo: () => invoke("mcp_info"),
  mcpSelftest: () => invoke("mcp_selftest"),
  mcpNewToken: () => invoke("mcp_new_token"),
  mcpTunnelStatus: () => invoke("mcp_tunnel_status"),
  mcpTunnelSet: (on) => invoke("mcp_tunnel_set", { on }),
  mcpOauthPending: () => invoke("mcp_oauth_pending"),
  mcpOauthDecide: (id, allow) => invoke("mcp_oauth_decide", { id, allow }),
  mcpOauthClients: () => invoke("mcp_oauth_clients"),
  mcpOauthRevoke: (id) => invoke("mcp_oauth_revoke", { id }),
  aiconnectOverview: () => invoke("aiconnect_overview"),
  arnetLlmModels: () => invoke("arnet_llm_models"),
  arnetLlmRuntimeStatus: () => invoke("arnet_llm_runtime_status"),
  arnetLlmPlan: () => invoke("arnet_llm_plan"),
  arnetLlmPreview: (modelName, prompt) => invoke("arnet_llm_preview", { modelName, prompt }),
  arnetLlmAgentPreview: (agentId, modelName, prompt, acknowledged) => invoke("arnet_llm_agent_preview", { agentId, modelName, prompt, acknowledged }),
  arnetLlmAgentTask: (agentId, prompt, acknowledged) => invoke("arnet_llm_agent_task", { agentId, prompt, acknowledged }),
  arnetLlmRuntimeInstall: (acknowledged) => invoke("arnet_llm_runtime_install", { acknowledged }),
  arnetLlmReleaseOpen: () => invoke("arnet_llm_release_open"),
  arnetLlmImport: (expectedSha256, licenseAccepted) => invoke("arnet_llm_import", { expectedSha256, licenseAccepted }),
  arnetLlmCatalog: () => invoke("arnet_llm_catalog"),
  arnetLlmCatalogDownload: (id, licenseAccepted) => invoke("arnet_llm_catalog_download", { id, licenseAccepted }),
  arnetLlmCatalogProgress: () => invoke("arnet_llm_catalog_progress"),
  arnetLlmCatalogCancel: () => invoke("arnet_llm_catalog_cancel"),
  ollamaPull: (name) => invoke("ollama_pull", { name }),
  dunkyToevoegen: () => invoke("dunky_toevoegen"),
  ollamaPullProgress: () => invoke("ollama_pull_progress"),
  ollamaDelete: (name) => invoke("ollama_delete", { name }),
  ollamaUnload: (name) => invoke("ollama_unload", { name }),
  ollamaBenchmark: (name) => invoke("ollama_benchmark", { name }),
  ollamaOpenDownload: () => invoke("ollama_open_download"),
  browserOpen: (input, isPrivate, profile) => invoke("browser_open", { input, private: isPrivate, profile }),
  browserExternalOpen: (input) => invoke("browser_external_open", { input }),
  browserDownloads: () => invoke("browser_downloads"),
  browserDownloadOpen: (id, folder) => invoke("browser_download_open", { id, folder }),
  browserTabs: () => invoke("browser_tabs"),
  browserGo: (label, input) => invoke("browser_go", { label, input }),
  browserAction: (label, action) => invoke("browser_action", { label, action }),
  browserBookmarks: () => invoke("browser_bookmarks"),
  browserAddBookmark: (title, url) => invoke("browser_add_bookmark", { title, url }),
  browserDeleteBookmark: (id) => invoke("browser_delete_bookmark", { id }),
  browserHistory: (query) => invoke("browser_history", { query }),
  browserClearHistory: () => invoke("browser_clear_history"),
  browserWorkspaces: () => invoke("browser_workspaces"),
  browserSaveWorkspace: (name, urls, agentId) => invoke("browser_save_workspace", { name, urls, agentId }),
  browserDeleteWorkspace: (id) => invoke("browser_delete_workspace", { id }),
  browserOpenWorkspace: (id) => invoke("browser_open_workspace", { id }),
  browserAsk: (agentId, url, question) => invoke("browser_ask", { agentId, url, question }),
  browserAssign: (agentId, url, instruction) => invoke("browser_assign", { agentId, url, instruction }),
  browserEmbedOpen: (input, bounds) => invoke("browser_embed_open", { input, bounds }),
  browserEmbedTabs: () => invoke("browser_embed_tabs"),
  browserEmbedMode: () => invoke("browser_embed_mode"),
  browserEmbedShow: (label, bounds) => invoke("browser_embed_show", { label, bounds }),
  browserEmbedGo: (label, input) => invoke("browser_embed_go", { label, input }),
  browserEmbedAction: (label, action) => invoke("browser_embed_action", { label, action }),
  testSupabase: () => invoke("test_supabase"),
  accountStatus: () => invoke("account_status"),
  accountSignIn: (email, password) => invoke("account_sign_in", { email, password }),
  accountSignOut: () => invoke("account_sign_out"),
  accountOptions: () => invoke("account_options"),
  ariaTargets: () => invoke("aria_targets"),
  ariaOpenFolder: (id) => invoke("aria_open_folder", { id }),
  ariaDestination: (id, sub) => invoke("aria_destination", { id, sub }),
  ariaPageState: (url) => invoke("aria_page_state", { url }),
  ariaCheck: (niveau) => invoke("aria_check", { niveau }),
  ariaSearchFiles: (query) => invoke("aria_search_files", { query }),
  ariaOpenFile: (path, confirmed) => invoke("aria_open_file", { path, confirmed: confirmed ?? false }),
  ariaFullAccess: () => invoke("aria_full_access"),
  ariaSetFullAccess: (on, source) => invoke("aria_set_full_access", { on, source }),
  ariaOpenApp: (id) => invoke("aria_open_app", { id }),
  ariaLaunchApp: (id) => invoke("aria_launch_app", { id }),
  ariaAllowApp: (id, allow) => invoke("aria_allow_app", { id, allow }),
  computerOverview: () => invoke("computer_overview"),
  computerGrant: (path, schrijven) => invoke("computer_grant", { path, schrijven }),
  computerRevoke: (path) => invoke("computer_revoke", { path }),
  computerProgram: (id, allow) => invoke("computer_program", { id, allow }),
  computerControl: (on) => invoke("computer_control", { on }),
  computerBackups: () => invoke("computer_backups"),
  computerRestore: (name) => invoke("computer_restore", { name }),
  ariaLatestFiles: (exts, query, folder) => invoke("aria_latest_files", { exts, query, folder }),
  ariaOpenWith: (appId, path) => invoke("aria_open_with", { appId, path }),
  ariaOrganize: (name, files, mode, confirmed) => invoke("aria_organize", { name, files, mode, confirmed }),
  ariaUndoMove: (items) => invoke("aria_undo_move", { items }),
  ariaRename: (path, newName, confirmed) => invoke("aria_rename", { path, newName, confirmed }),
  ariaCloseApp: (id, confirmed) => invoke("aria_close_app", { id, confirmed }),
  ariaFocusApp: (id) => invoke("aria_focus_app", { id }),
  ariaRunningApps: () => invoke("aria_running_apps"),
  ariaReadPage: (url) => invoke("aria_read_page", { url }),
  ariaFavicon: (host) => invoke("aria_favicon", { host }),
  ariaImage: (url) => invoke("aria_image", { url }),
  ariaFormFill: (label, wanted, value) => invoke("aria_form_fill", { label, wanted, value }),
  ariaFormSubmit: (label, form, confirmed) => invoke("aria_form_submit", { label, form, confirmed }),
  ariaCapabilities: () => invoke("aria_capabilities"),
  ariaRevoke: (id) => invoke("aria_revoke", { id }),
  licenses: () => invoke("licenses"),
  aiUsageByModel: (periode) => invoke("ai_usage_by_model", { periode }),
  ariaModelChoices: () => invoke("aria_model_choices"),
  ariaAgentExperience: (agent) => invoke("aria_agent_experience", { agent }),
  ariaHistory: (limit) => invoke("aria_history", { limit }),
  ariaReadDocument: (path) => invoke("aria_read_document", { path }),
  ariaSummarizeDocument: (path, question) => invoke("aria_summarize_document", { path, question }),
  ariaWeather: (place, day) => invoke("aria_weather", { place, day }),
  ariaNews: (topic) => invoke("aria_news", { topic }),
  ariaWebSearch: (query) => invoke("aria_web_search", { query }),
  ariaWebResearch: (query) => invoke("aria_web_research", { query }),
  ariaSearchConversations: (query, excludeConversationId, limit) =>
    invoke("aria_search_conversations", { query, excludeConversationId: excludeConversationId ?? null, limit: limit ?? null }),
  ariaHardware: () => invoke("aria_hardware"),
  ariaPrograms: () => invoke("aria_programs"),
  ariaCreateFile: (folder, name, content, overwrite, confirmed) => invoke("aria_create_file", { folder, name, content, overwrite, confirmed }),
  ariaWebsite: (conversation, soort, naam, opdracht, url, paginas) => invoke("aria_website", { conversation, soort, naam, opdracht, url, paginas }),
  ariaOpenUrl: (input) => invoke("aria_open_url", { input }),
  ariaArnetSourceStatus: () => invoke("aria_arnet_source_status"),
  ariaArnetSourcePick: () => invoke("aria_arnet_source_pick"),
  ariaArnetSourceSet: (path) => invoke("aria_arnet_source_set", { path }),
  ariaArnetSourceFiles: (sub) => invoke("aria_arnet_source_files", { sub }),
  ariaArnetSourceRead: (path, from, to) => invoke("aria_arnet_source_read", { path, from: from ?? null, to: to ?? null }),
  ariaArnetSourceSearch: (query) => invoke("aria_arnet_source_search", { query }),
  ariaArnetSourceDiff: () => invoke("aria_arnet_source_diff"),
  ariaArnetSourceEdit: (path, oldText, newText, reason, confirmed) => invoke("aria_arnet_source_edit", { path, oldText, newText, reason, confirmed }),
  ariaArnetSourceRestore: (backupId) => invoke("aria_arnet_source_restore", { backupId }),
  ariaArnetSourceBackups: () => invoke("aria_arnet_source_backups"),
  ariaArnetSourceTest: (target) => invoke("aria_arnet_source_test", { target }),
  ariaTerminalRun: (opdracht, map) => invoke("aria_terminal_run", { opdracht, map }),
  ariaTerminalTask: (gesprek, aan) => invoke("aria_terminal_taak", { gesprek, aan }),
  ariaTerminalSelfAllowed: (gesprek, opdracht) => invoke("aria_terminal_zelf_mag", { gesprek, opdracht }),
  ariaTerminalSelfRun: (gesprek, opdracht, map) => invoke("aria_terminal_zelf", { gesprek, opdracht, map }),
  ariaLog: (kind, target, outcome, detail) => invoke("aria_log", { kind, target, outcome, detail }),
  accountSignUp: (email, password) => invoke("account_sign_up", { email, password }),
  accountResend: (email) => invoke("account_resend", { email }),
  accountRecover: (email) => invoke("account_recover", { email }),
  accountResetPassword: (email, code, password) => invoke("account_reset_password", { email, code, password }),
  accountOauth: (provider) => invoke("account_oauth", { provider }),
  teamTemplates: () => invoke("team_templates"),
  teamAll: () => invoke("team_all"),
  teamAdd: (templateId, profile) => invoke("team_add", { templateId, profile }),
  teamUpdate: (id, profile) => invoke("team_update", { id, profile }),
  teamSetStatus: (id, status, transferTo) => invoke("team_set_status", { id, status, transferTo }),
  teamDuplicate: (id, name) => invoke("team_duplicate", { id, name }),
  teamOpenWork: (id) => invoke("team_open_work", { id }),
  onboardingLoad: () => invoke("onboarding_load"),
  onboardingSave: (draft) => invoke("onboarding_save", { draft }),
  onboardingIdeas: (kinds, goals) => invoke("onboarding_ideas", { kinds, goals }),
  onboardingAutomations: (templates) => invoke("onboarding_automations", { templates }),
  onboardingFinish: (draft) => invoke("onboarding_finish", { draft }),
  listAgents: () => invoke("list_agents"),
  setAgentLimits: (agentId, autoLimitCents, hardLimitCents) =>
    invoke("set_agent_limits", { agentId, autoLimitCents, hardLimitCents }),
  listPlatforms: () => invoke("list_platforms"),
  workList: () => invoke("work_list"),
  workNeedsUser: () => invoke("work_needs_user"),
  workSteps: (id) => invoke("work_steps", { id }),
  workReportExport: (id) => invoke("work_report_export", { id }),
  workOverview: (id) => invoke("work_overview", { id }),
  workTrainingExport: () => invoke("work_training_export"),
  workRate: (id, rating, feedback) => invoke("work_rate", { id, rating, feedback }),
  workRating: (id) => invoke("work_rating", { id }),
  leerbankOverzicht: () => invoke("leerbank_overzicht"),
  leerbankKlaarzetten: () => invoke("leerbank_klaarzetten"),
  leerbankWeghouden: (id) => invoke("leerbank_weghouden", { id }),
  leerbankWissen: () => invoke("leerbank_wissen"),
  leerbankVersturen: (id) => invoke("leerbank_versturen", { id }),
  leerbankIntrekken: (id) => invoke("leerbank_intrekken", { id }),
  toolLatency: () => invoke("tool_latency"),
  resourceMonitor: () => invoke("resource_monitor"),
  speechLatency: () => invoke("speech_latency"),
  recordSpeechTiming: (step, ms, ok) => invoke("record_speech_chain_timing", { step, ms: Math.max(0, Math.round(ms)), ok }),
  toolRegistry: () => invoke("tool_registry"),
  devActivity: () => invoke("dev_activity"),
  codeerhulpOverzicht: () => invoke("codeerhulp_overzicht"),
  codeerhulpInstalleren: (id) => invoke("codeerhulp_installeren", { id }),
  aiProefStarten: () => invoke("ai_proef_starten"),
  skillDeactivate: (naam) => invoke("skill_deactivate", { naam }),
  skillActivate: (naam) => invoke("skill_activate", { naam }),
  liveShell: (limit) => invoke("live_shell", { limit }),
  softwareRegistry: () => invoke("software_registry"),
  connectorsList: () => invoke("connectors_list"),
  serverPackStatus: () => invoke("serverpakket_status"),
  serverPackStart: (id) => invoke("serverpakket_start", { id }),
  serverPackStop: (id) => invoke("serverpakket_stop", { id }),
  serverPackRemove: (id, data) => invoke("serverpakket_remove", { id, data }),
  connectorAdd: (server) => invoke("connector_add", { server }),
  connectorDelete: (id) => invoke("connector_delete", { id }),
  connectorRefresh: (id) => invoke("connector_refresh", { id }),
  connectorPermission: (id, tool, permission) => invoke("connector_permission", { id, tool, permission }),
  commanderPropose: (text) => invoke("commander_propose", { text }),
  commanderStart: (plan) => invoke("commander_start", { plan }),
  skillsList: () => invoke("skills_list"),
  skillSave: (skill) => invoke("skill_save", { skill }),
  skillDelete: (id) => invoke("skill_delete", { id }),
  skillRun: (id, values) => invoke("skill_run", { id, values }),
  workflowsList: () => invoke("workflows_list"),
  workflowSave: (name, description, plan) => invoke("workflow_save", { name, description, plan }),
  workflowDelete: (id) => invoke("workflow_delete", { id }),
  workflowStart: (id, values) => invoke("workflow_start", { id, values }),
  workBoard: (rootId) => invoke("work_board", { rootId }),
  workStalled: () => invoke("work_stalled"),
  workToday: () => invoke("work_today"),
  workTools: () => invoke("work_tools"),
  workCreate: (work) => invoke("work_create", { work }),
  workCancel: (id) => invoke("work_cancel", { id }),
  dashboardKpis: (days) => invoke("dashboard_kpis", { days }),
  todosList: () => invoke("todos_list"),
  todoAdd: (title, due) => invoke("todo_add", { title, due }),
  todoDone: (id, done) => invoke("todo_done", { id, done }),
  todoDelete: (id) => invoke("todo_delete", { id }),
  filesList: () => invoke("files_list"),
  filesOpen: (path) => invoke("files_open", { path }),
  filesSaveReport: (title, content) => invoke("files_save_report", { title, content }),
  workspacesOverview: () => invoke("workspaces_overview"),
  workspaceCreate: (name, kinds) => invoke("workspace_create", { name, kinds }),
  workspaceChoose: (id) => invoke("workspace_choose", { id }),
  backgroundStatus: () => invoke("background_status"),
  backgroundSave: (keuzes) => invoke("background_save", { keuzes }),
  automationsList: () => invoke("automations_list"),
  automationRuns: (id) => invoke("automation_runs", { id }),
  automationCreate: (automation, requestKey) => invoke("automation_create", { automation, requestKey: requestKey ?? null }),
  automationUpdate: (id, automation) => invoke("automation_update", { id, automation }),
  automationSetStatus: (id, status) => invoke("automation_set_status", { id, status }),
  automationRunNow: (id) => invoke("automation_run_now", { id }),
  automationTimezone: () => invoke("automation_timezone"),
  automationSuggestions: () => invoke("automation_suggestions"),
  automationSuggestionDismiss: (key) => invoke("automation_suggestion_dismiss", { key }),
  connectorPreferencesList: (connector) => invoke("connector_preferences_list", { connector: connector ?? null }),
  connectorPreferenceSave: (connector, title, content) => invoke("connector_preference_save", { connector, title, content }),
  workRetry: (id) => invoke("work_retry", { id }),
  workInlogvensterTonen: (id) => invoke("work_inlogvenster_tonen", { id }),
  workRunNow: () => invoke("work_run_now"),
  memoryList: (agentId) => invoke("memory_list", { agentId }),
  memoryAdd: (memory) => invoke("memory_add", { memory }),
  memoryUpdate: (id, memory) => invoke("memory_update", { id, memory }),
  memoryApprove: (id) => invoke("memory_approve", { id }),
  memoryMarkChecked: (id) => invoke("memory_mark_checked", { id }),
  memoryProposeStartset: () => invoke("memory_propose_startset"),
  memoryDelete: (id) => invoke("memory_delete", { id }),
  memoryOverview: () => invoke("memory_overview"),
  memoryExport: (agent) => invoke("memory_export", { agent }),
  memoryWipe: (agent) => invoke("memory_wipe", { agent }),
  evalOverview: (agentId) => invoke("eval_overview", { agentId }),
  evalAddCase: (agentId, name, prompt, expected, method, mode, tools) =>
    invoke("eval_add_case", { agentId, name, prompt, expected, method, mode: mode ?? null, tools: tools ?? null }),
  evalDeleteCase: (id) => invoke("eval_delete_case", { id }),
  evalAddStarter: (agentId) => invoke("eval_add_starter", { agentId }),
  evalResults: (runId) => invoke("eval_results", { runId }),
  evalRun: (agentId, config) => invoke("eval_run", { agentId, config }),
  evalTeamOverview: () => invoke("eval_team_overview"),
  evalCompareModels: (agentId, provider, model) => invoke("eval_compare_models", { agentId, provider, model }),
  improveOverview: (agentId) => invoke("improve_overview", { agentId }),
  improveSetPolicy: (agentId, mode) => invoke("improve_set_policy", { agentId, mode }),
  improvePropose: (agentId) => invoke("improve_propose", { agentId }),
  improveTest: (id) => invoke("improve_test", { id }),
  improveActivate: (id) => invoke("improve_activate", { id }),
  improveReject: (id) => invoke("improve_reject", { id }),
  improveRollBack: (id) => invoke("improve_roll_back", { id }),
  improveDataset: (agentId) => invoke("improve_dataset", { agentId }),
  quickTasks: () => invoke("quick_tasks"),
  quickRun: (taskId, values) => invoke("quick_run", { taskId, values }),
  quickBenchmark: (agentId) => invoke("quick_benchmark", { agentId }),
  contentMake: (date, topic, audience, channels) => invoke("content_make", { date, topic, audience, channels }),
  contentWeek: (date) => invoke("content_week", { date }),
  contentWeeks: () => invoke("content_weeks"),
  contentUpdate: (id, text, hashtags) => invoke("content_update", { id, text, hashtags }),
  contentStatus: (id, status) => invoke("content_status", { id, status }),
  contentDeleteWeek: (week) => invoke("content_delete_week", { week }),
  learnOverview: () => invoke("learn_overview"),
  learnAdd: (source) => invoke("learn_add", { source }),
  learnAnalyze: (id) => invoke("learn_analyze", { id }),
  learnSetActive: (id, active) => invoke("learn_set_active", { id, active }),
  learnDelete: (id) => invoke("learn_delete", { id }),
  learnLesson: (id, approve) => invoke("learn_lesson", { id, approve }),
  learnSkill: (id) => invoke("learn_skill", { id }),
  learnSetEnabled: (on) => invoke("learn_set_enabled", { on }),
  learnEmbedModel: (model) => invoke("learn_embed_model", { model }),
  learnSearch: (agentId, query) => invoke("learn_search", { agentId, query }),
  learnExport: (agentId) => invoke("learn_export", { agentId }),
  learnPickFile: () => invoke("learn_pick_file"),
  creativeOverview: (refresh) => invoke("creative_overview", { refresh }),
  creativeDownload: (kind, modelId) => invoke("creative_download", { kind, modelId }),
  creativeModelRemove: (modelId) => invoke("creative_model_remove", { modelId }),
  creativeCreate: (kind, modelId, params, projectId, sceneId) => invoke("creative_create", { kind, modelId, params, projectId, sceneId }),
  creativeMontage: (params, projectId) => invoke("creative_montage", { params, projectId }),
  creativeJobs: (limit) => invoke("creative_jobs", { limit }),
  creativeCancel: (id) => invoke("creative_cancel", { id }),
  creativeAssets: (limit) => invoke("creative_assets", { limit }),
  creativePreview: (path) => invoke("creative_preview", { path }),
  creativeOpen: (path) => invoke("creative_open", { path }),
  creativeOpenFolder: () => invoke("creative_open_folder"),
  creativePickFile: (kind) => invoke("creative_pick_file", { kind }),
  creativeProjects: () => invoke("creative_projects"),
  creativeProjectCreate: (name, brief) => invoke("creative_project_create", { name, brief }),
  creativeProjectDelete: (id) => invoke("creative_project_delete", { id }),
  creativeScenes: (projectId) => invoke("creative_scenes", { projectId }),
  creativeScenesSave: (projectId, scenes) => invoke("creative_scenes_save", { projectId, scenes }),
  creativeStoryboard: (projectId, script) => invoke("creative_storyboard", { projectId, script }),
  creativeImprovePrompt: (text) => invoke("creative_improve_prompt", { text }),
  creativePublication: (about) => invoke("creative_publication", { about }),
  finopsPolicy: () => invoke("finops_policy"),
  finopsPolicySave: (policy) => invoke("finops_policy_save", { policy }),
  finopsPending: () => invoke("finops_pending"),
  finopsOpenrouterPrice: (model) => invoke("finops_openrouter_price", { model }),
  agentModelReference: (provider, model, eurPerUsd) => invoke("agent_model_reference", { provider, model, eurPerUsd }),
  finopsReconcileCandidates: () => invoke("finops_reconcile_candidates"),
  finopsVerifyOpenrouter: (reservationId) => invoke("finops_verify_openrouter", { reservationId }),
  finopsApproveEurConversion: (reservationId, fxEurPerUsdPpm, fxSource) =>
    invoke("finops_approve_eur_conversion", { reservationId, fxEurPerUsdPpm, fxSource }),
  finopsAccountSnapshots: () => invoke("finops_account_snapshots"),
  finopsCaptureAccountDay: (provider, utcDay) =>
    invoke("finops_capture_account_day", { provider, utcDay }),
  finopsIntegrityAudit: () => invoke("finops_integrity_audit"),
  agentSettings: (agentId) => invoke("agent_settings", { agentId }),
  agentSettingsSave: (agentId, config, note) => invoke("agent_settings_save", { agentId, config, note }),
  agentSettingsRestore: (agentId, version) => invoke("agent_settings_restore", { agentId, version }),
  agentSettingsReset: (agentId) => invoke("agent_settings_reset", { agentId }),
  agentSettingsExport: (agentId) => invoke("agent_settings_export", { agentId }),
  agentSettingsImport: (agentId, text) => invoke("agent_settings_import", { agentId, text }),
  agentSettingsTest: (agentId, config, prompt) => invoke("agent_settings_test", { agentId, config, prompt }),
  agentsOverview: () => invoke("agents_overview"),
  agentPresets: (agentId) => invoke("agent_presets", { agentId }),
  agentApplyPreset: (agentId, preset) => invoke("agent_apply_preset", { agentId, preset }),
  ariaAgentWijzigen: (agent, change, confirmed) => invoke("aria_agent_wijzigen", { agent, change, confirmed }),
  ariaInstellingenTonen: (onderwerp) => invoke("aria_instellingen_tonen", { onderwerp }),
  ariaInstellingVoorstellen: (sleutel, waarde, door) => invoke("aria_instelling_voorstellen", { sleutel, waarde, door }),
  ariaInstellingBevestigen: (id) => invoke("aria_instelling_bevestigen", { id }),
  ariaInstellingAfwijzen: (id) => invoke("aria_instelling_afwijzen", { id }),
  ariaInstellingenGeschiedenis: (periode, filter) => invoke("aria_instellingen_geschiedenis", { periode, filter }),
  ariaInstellingTerugzetten: (id, door) => invoke("aria_instelling_terugzetten", { id, door }),
  ariaShopifyRechtOpdracht: (rechten) => invoke("aria_shopify_recht_opdracht", { rechten }),
  inlogLijst: () => invoke("inlog_lijst"),
  inlogOpslaan: (inlog) => invoke("inlog_opslaan", { inlog }),
  inlogVerwijderen: (id) => invoke("inlog_verwijderen", { id }),
  agentsUseDefaultModel: (replaceOverrides) => invoke("agents_use_default_model", { replaceOverrides }),
  agentsInvalidModels: () => invoke("agents_invalid_models"),
  agentsRepairModels: () => invoke("agents_repair_models"),
  aiRegisterOverview: () => invoke("ai_register_overview"),
  aiRegisterVerify: (provider) => invoke("ai_register_verify", { provider }),
  agentSetModel: (agentId, provider, model) => invoke("agent_set_model", { agentId, provider, model }),
  setPlatformLimit: (platform, hardLimitCents) => invoke("set_platform_limit", { platform, hardLimitCents }),
  listTasks: (limit) => invoke("list_tasks", { limit }),
  businessReasoningPreview: (taskId) => invoke("business_reasoning_preview", { taskId }),
  localReasoning: (taskId, consent) => invoke("local_reasoning_analyze", { taskId, consent }),
  listApprovals: (status, limit) => invoke("list_approvals", { status, limit }),
  decideApproval: (id, approve, reason, note, onlyStep) => invoke("decide_approval", { id, approve, reason: reason ?? null, note: note ?? null, onlyStep: onlyStep ?? false }),
  conceptUseImproved: (id) => invoke("concept_use_improved", { id }),
  conceptRestoreOriginal: (id) => invoke("concept_restore_original", { id }),
  runtimeStatus: () => invoke("runtime_status"),
  latestBriefing: () => invoke("latest_briefing"),
  briefingRefreshNow: () => invoke("briefing_refresh_now"),
  briefingSendNow: () => invoke("briefing_send_now"),
  clearDemo: () => invoke("clear_demo"),
  shopifyTest: () => invoke("shopify_test"),
  shopifySyncNow: () => invoke("shopify_sync_now"),
  shopifySummary: () => invoke("shopify_summary"),
  shopifyProducts: () => invoke("shopify_products"),
  shopProductImage: (productKey, remoteUrl) => invoke("shop_product_image", { productKey, remoteUrl: remoteUrl ?? null }),
  shopProductImagePick: (productKey) => invoke("shop_product_image_pick", { productKey }),
  shopProductImageRemove: (productKey) => invoke("shop_product_image_remove", { productKey }),
  shopifyOrders: (limit) => invoke("shopify_orders", { limit }),
  businessOverview: () => invoke("business_overview"),
  businessRuleSet: (rule) => invoke("business_rule_set", { rule }),
  businessPause: (paused) => invoke("business_pause", { paused }),
  businessRecheckNow: () => invoke("business_recheck_now"),
  shopifyVariants: () => invoke("shopify_variants"),
  shopifyChange: (kind, variant, value) => invoke("shopify_change", { kind, variant, value }),
  bolStatus: () => invoke("bol_status"),
  bolSyncNow: () => invoke("bol_sync_now"),
  bolOffers: () => invoke("bol_offers"),
  bolChange: (kind, offer, value) => invoke("bol_change", { kind, offer, value }),
  wooStatus: () => invoke("woo_status"),
  wooSyncNow: () => invoke("woo_sync_now"),
  wooItems: () => invoke("woo_items"),
  wooChange: (kind, item, value) => invoke("woo_change", { kind, item, value }),
  amazonStatus: () => invoke("amazon_status"),
  amazonSyncNow: () => invoke("amazon_sync_now"),
  amazonItems: () => invoke("amazon_items"),
  amazonChange: (kind, sku, value) => invoke("amazon_change", { kind, sku, value }),
  shopContext: () => invoke("shop_context"),
  proofStatus: () => invoke("proof_status"),
  proofStart: (variant) => invoke("proof_start", { variant }),
  proofRevert: () => invoke("proof_revert"),
  proofProduct: () => invoke("proof_product"),
  eventConfig: () => invoke("event_config"),
  eventConfigSet: (enabled, maxPerDay) => invoke("event_config_set", { enabled, maxPerDay }),
  eventKinds: () => invoke("event_kinds"),
  eventKindSet: (kind, enabled, maxPerDay) => invoke("event_kind_set", { kind, enabled, maxPerDay }),
  selfDoneToday: () => invoke("self_done_today"),
  eventRuns: () => invoke("event_runs"),
  eventMailWork: () => invoke("event_mail_work"),
  eventMailConcept: (workId) => invoke("event_mail_concept", { workId }),
  eventMailPropose: (workId, app, to, subject, body) => invoke("event_mail_propose", { workId, app, to, subject, body }),
  eventSuggestions: () => invoke("event_suggestions"),
  eventMailProposeBundle: (app) => invoke("event_mail_propose_bundle", { app: app ?? null }),
  shopRights: () => invoke("shop_rights"),
  shopRightsCheck: () => invoke("shop_rights_check"),
  connectionsCheckNow: () => invoke("connections_check_now"),
  restockSuggestions: () => invoke("restock_suggestions"),
  stockSyncGet: () => invoke("stock_sync_get"),
  stockSyncSet: (enabled, master) => invoke("stock_sync_set", { enabled, master }),
  stockSyncPlan: (master) => invoke("stock_sync_plan", { master }),
  stockDeductGet: () => invoke("stock_deduct_get"),
  stockDeductSet: (enabled) => invoke("stock_deduct_set", { enabled }),
  stockSyncRun: (master) => invoke("stock_sync_run", { master }),
  listNotifications: (limit) => invoke("list_notifications", { limit }),
  sendTestNotification: () => invoke("send_test_notification"),
  notificationsCheckNow: () => invoke("notifications_check_now"),
  financeOverview: () => invoke("finance_overview"),
  financeSetCost: (productId, costCents) => invoke("finance_set_cost", { productId, costCents }),
  financeLatestReport: () => invoke("finance_latest_report"),
  cashflowOverview: (horizonDays) => invoke("cashflow_overview", { horizonDays }),
  cashflowSimulate: (input) => invoke("cashflow_simulate", { input }),
  cashflowCreateRecurring: (item) => invoke("cashflow_create_recurring", { item }),
  cashflowToggleRecurring: (id, active) => invoke("cashflow_toggle_recurring", { id, active }),
  cashflowDeleteRecurring: (id) => invoke("cashflow_delete_recurring", { id }),
  eventRulesList: () => invoke("event_rules_list"),
  eventRulesRuns: (limit) => invoke("event_rules_runs", { limit }),
  eventRuleCreate: (rule) => invoke("event_rule_create", { rule }),
  eventRuleToggle: (id, active) => invoke("event_rule_toggle", { id, active }),
  eventRuleDelete: (id) => invoke("event_rule_delete", { id }),
  eventRulesEvaluate: () => invoke("event_rules_evaluate"),
  customerRfmOverview: () => invoke("customer_rfm_overview"),
  customerRfmPropose: (customerName, segment, note) => invoke("customer_rfm_propose", { customerName, segment, note }),
  competitorList: () => invoke("competitor_list"),
  competitorCreate: (watch) => invoke("competitor_create", { watch }),
  competitorDelete: (id) => invoke("competitor_delete", { id }),
  competitorCheck: (id) => invoke("competitor_check", { id }),
  competitorSnapshots: (watchId, limit) => invoke("competitor_snapshots", { watchId, limit: limit ?? null }),
  competitorPropose: (id, note) => invoke("competitor_propose", { id, note: note ?? null }),
  reminderChainOverview: () => invoke("reminder_chain_overview"),
  reminderChainPropose: (invoiceId, stage) => invoke("reminder_chain_propose", { invoiceId, stage }),
  ceoScorecardGet: () => invoke("ceo_scorecard_get"),
  ceoScorecardNotify: () => invoke("ceo_scorecard_notify"),
  retainersList: () => invoke("retainers_list"),
  retainerCreate: (retainer) => invoke("retainer_create", { retainer }),
  retainerToggle: (id, active) => invoke("retainer_toggle", { id, active }),
  retainerDelete: (id) => invoke("retainer_delete", { id }),
  retainerGenerateNow: (id) => invoke("retainer_generate_now", { id }),
  retainersGenerateDue: () => invoke("retainers_generate_due"),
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
  supportResolveUncertain: (id, sent) => invoke("support_resolve_uncertain", { id, sent }),
  supportRequestReply: (id, text) => invoke("support_request_reply", { id, text }),
  marketingOverview: () => invoke("marketing_overview"),
  marketingSeo: () => invoke("marketing_seo"),
  marketingSyncNow: () => invoke("marketing_sync_now"),
  marketingAccounts: () => invoke("marketing_accounts"),
  marketingCheckToken: () => invoke("marketing_check_token"),
  marketingConcept: (productId, kind) => invoke("marketing_concept", { productId, kind }),
  proxyStatus: () => invoke("proxy_status"),
  updateCheck: () => invoke("update_check"),
  updateInstall: () => invoke("update_install"),
  commandInterpret: (text) => invoke("command_interpret", { text }),
  assistantAsk: (agent, conversationId, text, onText, attachments, turn, onStage) => {
    const channel = new Channel<string>();
    channel.onmessage = onText ?? (() => {});
    // B263: echte werkstappen (soort, uitleg) terwijl het antwoord ontstaat.
    const stages = new Channel<[string, string]>();
    stages.onmessage = ([kind, detail]) => onStage?.(kind, detail);
    return invoke("assistant_ask", { agent, conversationId, text, attachments: attachments ?? [], turn: turn ?? null, onText: channel, onStage: stages });
  },
  assistantStop: (turn) => invoke("assistant_stop", { turn }),
  assistantRecordAction: (agent, conversationId, command, outcome) => invoke("assistant_record_action", { agent, conversationId, command, outcome }),
  assistantSetModel: (id, provider, model) => invoke("assistant_set_model", { id, provider, model }),
  assistantNewLocal: (map, nieuw) => invoke("assistant_new_local", { map, nieuw }),
  assistantSetWerkmap: (id, map) => invoke("assistant_set_werkmap", { id, map }),
  werkmapBasis: () => invoke("werkmap_basis"),
  sessieStatussen: () => invoke("sessie_statussen"),
  sessieMelden: (id, bezig, wacht) => invoke("sessie_melden", { id, bezig, wacht }),
  sessieGelezen: (id) => invoke("sessie_gelezen", { id }),
  sessieGeheugenOverzicht: (behalve) => invoke("sessie_geheugen_overzicht", { behalve }),
  sessieLezen: (id, eigen) => invoke("sessie_lezen", { id, eigen }),
  werkmapKiezen: () => invoke("werkmap_kiezen"),
  werkmapOpenen: (conversation) => invoke("werkmap_openen", { conversation }),
  werkmapBekijken: (conversation, sub) => invoke("werkmap_bekijken", { conversation, sub }),
  werkmapLezen: (conversation, path, from, to) => invoke("werkmap_lezen", { conversation, path, from, to }),
  werkmapZoeken: (conversation, query) => invoke("werkmap_zoeken", { conversation, query }),
  werkmapWijzigen: (conversation, path, oldText, newText, reason, confirmed) => invoke("werkmap_wijzigen", { conversation, path, oldText, newText, reason, confirmed }),
  werkmapTerugzetten: (conversation, backupId) => invoke("werkmap_terugzetten", { conversation, backupId }),
  assistantAttach: (name, data) => invoke("assistant_attach", { name, data }),
  assistantConversations: (agent) => invoke("assistant_conversations", { agent: agent ?? null }),
  assistantView: (id) => invoke("assistant_view", { id }),
  assistantDelete: (id) => invoke("assistant_delete", { id }),
  assistantSearch: (agent, query, archived) => invoke("assistant_search", { agent, query, archived }),
  assistantRename: (id, title) => invoke("assistant_rename", { id, title }),
  assistantSetPinned: (id, pinned) => invoke("assistant_set_pinned", { id, pinned }),
  assistantSetArchived: (id, archived) => invoke("assistant_set_archived", { id, archived }),
  assistantDuplicate: (id) => invoke("assistant_duplicate", { id }),
  assistantRewind: (id, messageId) => invoke("assistant_rewind", { id, messageId }),
  sessieOverzicht: (id) => invoke("sessie_overzicht", { id }),
  sessieVerwijzingen: (id, verwijzingen) => invoke("sessie_verwijzingen", { id, verwijzingen }),
  antwoordcacheLegen: () => invoke("antwoordcache_legen"),
  commandExecute: (plan) => invoke("command_execute", { plan }),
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
  brainSearch: (query, language) => invoke("brain_search", { query, language: language ?? "en" }),
  brainAnswer: (question, language) => invoke("brain_answer", { query: question, language: language ?? "nl" }),
  brainPractice: (language, category) => invoke("brain_practice", { language: language ?? "nl", category: category ?? "alle" }),
  researchSearch: (query, origins) => invoke("research_search", { query, origins }),
  researchAnswer: (question, sources) => invoke("research_answer", { question, sources }),
  researchCards: (text) => invoke("research_cards", { text }),
  researchSaveBibtex: (sources) => invoke("research_save_bibtex", { sources }),
  researchSaveAnki: (cards) => invoke("research_save_anki", { cards }),
  appsOverview: () => invoke("apps_overview"),
  appsConnect: (app) => invoke("apps_connect", { app }),
  appsDisconnect: (app) => invoke("apps_disconnect", { app }),
  appsInbox: () => invoke("apps_inbox"),
  appsMailDraft: (mail, instruction) => invoke("apps_mail_draft", { mail, instruction }),
  appsMailSummary: (mails) => invoke("apps_mail_summary", { mails }),
  appsProposeMail: (app, to, subject, body, reply) => invoke("apps_propose_mail", { app, to, subject, body, reply }),
  appsAgenda: (days) => invoke("apps_agenda", { days }),
  appsProposeEvent: (app, title, start, end, location, description) => invoke("apps_propose_event", { app, title, start, end, location, description }),
  appsFiles: (app, query) => invoke("apps_files", { app, query }),
  appsImportFile: (app, id, scope, agents) => invoke("apps_import_file", { app, id, scope, agents }),
  appsNotionSearch: (query) => invoke("apps_notion_search", { query }),
  appsNotionImport: (id, scope, agents) => invoke("apps_notion_import", { id, scope, agents }),
  appsNotionPropose: (parent, parentTitle, title, text) => invoke("apps_notion_propose", { parent, parentTitle, title, text }),
  shopifyProductPropose: (title, description, price, images, tags) => invoke("shopify_product_propose", { title, description, price, images, tags }),
  appsMetaPropose: (network, text, imageFile, imageUrl, when) => invoke("apps_meta_propose", { network, text, imageFile, imageUrl, when }),
  appsWebhookSet: (slot, name, url) => invoke("apps_webhook_set", { slot, name, url }),
  appsWebhookDelete: (slot) => invoke("apps_webhook_delete", { slot }),
  appsWebhookPropose: (slot, message) => invoke("apps_webhook_propose", { slot, message }),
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
  voiceStatus: () => invoke("voice_status"),
  voiceInstallStt: (model) => invoke("voice_install_stt", { model }),
  voiceInstallEngine: () => invoke("voice_install_engine"),
  voiceInstallVoice: (id) => invoke("voice_install_voice", { id }),
  voiceInstallCustom: (id, onnxUrl, jsonUrl) => invoke("voice_install_custom", { id, onnxUrl, jsonUrl: jsonUrl?.trim() ? jsonUrl.trim() : null }),
  voiceDownloadProgress: () => invoke("voice_download_progress"),
  voiceRemoveVoice: (id) => invoke("voice_remove_voice", { id }),
  voiceTranscribe: (audio, lang) => invoke("voice_transcribe", { audio, lang }),
  voiceTranscribeTimed: (audio, lang, localOnly) => invoke("voice_transcribe_timed", { audio, lang, localOnly: localOnly ?? false }),
  voiceOnlineUsage: () => invoke("voice_online_usage"),
  voiceWords: () => invoke("voice_words"),
  voiceWordsAdd: (word) => invoke("voice_words_add", { word }),
  voiceWordsRemove: (word) => invoke("voice_words_remove", { word }),
  voiceWordsOptions: (whisperHint, relaties) => invoke("voice_words_options", { whisperHint, relaties }),
  voiceLiveBegin: () => invoke("voice_live_begin"),
  voiceLivePush: (audio) => invoke("voice_live_push", { audio }),
  voiceLiveEnd: () => invoke("voice_live_end"),
  voiceBargeBegin: () => invoke("voice_barge_begin"),
  voiceBargePush: (audio) => invoke("voice_barge_push", { audio }),
  voiceBargeEnd: () => invoke("voice_barge_end"),
  voiceSpeakStream: (text, lang, speed, onAudio, voice) => {
    const channel = new Channel<string>();
    channel.onmessage = onAudio;
    return invoke("voice_speak_stream", { text, lang, speed, voice: voice ?? null, onAudio: channel });
  },
  voiceLibrary: () => invoke("voice_library"),
  voiceDesign: (profile, text, confirm) => invoke("voice_design", { profile, text, confirm }),
  voiceDesignSave: (profile, generatedVoiceId) => invoke("voice_design_save", { profile, generatedVoiceId }),
  voiceSpeakCancel: () => invoke("voice_speak_cancel"),
  elevenlabsUsage: () => invoke("elevenlabs_usage"),
  voiceSpeak: (text, voice, speed) => invoke("voice_speak", { text, voice, speed }),
  voiceSave: (text, voice, speed) => invoke("voice_save", { text, voice, speed }),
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
  exposureToolsStatus: (postizUrl) => invoke("exposure_tools_status", { postizUrl: postizUrl ?? null }),
  exposureInstallTools: (packages) => invoke("exposure_install_tools", { packages }),
  exposureFetchMediaMetadata: (url) => invoke("exposure_fetch_media_metadata", { url }),
  exposureStartSearxng: () => invoke("exposure_start_searxng"),
  exposureListCampaigns: () => invoke("exposure_list_campaigns"),
  exposureSaveCampaign: (id, input) => invoke("exposure_save_campaign", { id, input }),
  exposureDeleteCampaign: (id) => invoke("exposure_delete_campaign", { id }),
  exposureCampaignOverview: (id) => invoke("exposure_campaign_overview", { id }),
  exposureRegenerateMediaKit: (id) => invoke("exposure_regenerate_media_kit", { id }),
  exposureAddAsset: (campaignId, input) => invoke("exposure_add_asset", { campaignId, input }),
  exposureDeleteAsset: (assetId) => invoke("exposure_delete_asset", { assetId }),
  exposureCalculateDeal: (input) => invoke("exposure_calculate_deal", { input }),
  exposurePickMediaFile: (kind) => invoke("exposure_pick_media_file", { kind }),
  exposureDiscoverProspects: (req) => invoke("exposure_discover_prospects", { req }),
  exposureListProspects: (campaignId, platform, status) =>
    invoke("exposure_list_prospects", { campaignId, platform: platform ?? null, status: status ?? null }),
  exposureAddProspect: (campaignId, input) => invoke("exposure_add_prospect", { campaignId, input }),
  exposureEnrichProspect: (prospectId) => invoke("exposure_enrich_prospect", { prospectId }),
  exposureUpdateProspectStatus: (prospectId, status) => invoke("exposure_update_prospect_status", { prospectId, status }),
  exposureDeleteProspect: (prospectId) => invoke("exposure_delete_prospect", { prospectId }),
  exposureSyncProspectRelation: (prospectId) => invoke("exposure_sync_prospect_relation", { prospectId }),
  exposureExportProspectsCsv: (campaignId) => invoke("exposure_export_prospects_csv", { campaignId }),
  exposureListOutreach: (campaignId) => invoke("exposure_list_outreach", { campaignId }),
  exposureOutreachTodayCount: (campaignId) => invoke("exposure_outreach_today_count", { campaignId }),
  exposureDraftBatchOutreach: (input) => invoke("exposure_draft_batch_outreach", { input }),
  exposureUpdateOutreachDraft: (outreachId, subject, body) => invoke("exposure_update_outreach_draft", { outreachId, subject, body }),
  exposureProposeOutreachSend: (outreachId, dailyLimit) =>
    invoke("exposure_propose_outreach_send", { outreachId, dailyLimit: dailyLimit ?? null }),
  exposureMarkOutreachSent: (outreachId) => invoke("exposure_mark_outreach_sent", { outreachId }),
  exposureRecordOutreachReply: (outreachId, input) => invoke("exposure_record_outreach_reply", { outreachId, input }),
  exposureDueFollowups: (campaignId) => invoke("exposure_due_followups", { campaignId }),
  exposureCreateFollowupDraft: (outreachId) => invoke("exposure_create_followup_draft", { outreachId }),
  exposureListDeals: (campaignId) => invoke("exposure_list_deals", { campaignId }),
  exposureCreateDeal: (campaignId, input) => invoke("exposure_create_deal", { campaignId, input }),
  exposureProposeDealApproval: (dealId) => invoke("exposure_propose_deal_approval", { dealId }),
  exposureUpdateDealStatus: (dealId, status) => invoke("exposure_update_deal_status", { dealId, status }),
  exposureVerifyClip: (dealId, input) => invoke("exposure_verify_clip", { dealId, input }),
  exposureListVerifications: (dealId) => invoke("exposure_list_verifications", { dealId }),
  exposureOwnChannels: (postizUrl) => invoke("exposure_own_channels", { postizUrl: postizUrl ?? null }),
  exposureListPublications: (campaignId) => invoke("exposure_list_publications", { campaignId }),
  exposureCreatePublication: (campaignId, input) => invoke("exposure_create_publication", { campaignId, input }),
  exposureUpdatePublication: (pubId, title, description, hashtags, scheduledAt) =>
    invoke("exposure_update_publication", { pubId, title, description, hashtags, scheduledAt: scheduledAt ?? null }),
  exposureProposePublication: (pubId) => invoke("exposure_propose_publication", { pubId }),
  exposureDeletePublication: (pubId) => invoke("exposure_delete_publication", { pubId }),
  exposureGenerateContentPack: (campaignId, extraNotes) => invoke("exposure_generate_content_pack", { campaignId, extraNotes }),
  exposureGenerateMultiHookPack: (campaignId, platform, extraNotes) =>
    invoke("exposure_generate_multi_hook_pack", { campaignId, platform, extraNotes }),
  exposureBuildVerticalClip: (campaignId, input) => invoke("exposure_build_vertical_clip", { campaignId, input }),
  exposureExportManualPack: (pubId) => invoke("exposure_export_manual_pack", { pubId }),
  exposureListPlans: (campaignId) => invoke("exposure_list_plans", { campaignId }),
  exposureGetPlan: (planId) => invoke("exposure_get_plan", { planId }),
  exposureGeneratePlan: (campaignId, horizonDays) => invoke("exposure_generate_plan", { campaignId, horizonDays }),
  exposureQuickLaunch: (input) => invoke("exposure_quick_launch", { input }),
  exposureApprovePlan: (planId) => invoke("exposure_approve_plan", { planId }),
  exposureSetPlanStatus: (planId, status) => invoke("exposure_set_plan_status", { planId, status }),
  exposureExecutePlanStep: (stepId) => invoke("exposure_execute_plan_step", { stepId }),
  exposureRunPlanTick: (planId) => invoke("exposure_run_plan_tick", { planId }),
};


const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const backend: Backend = inTauri ? tauriBackend : createMockBackend();

/** Tauri geeft fouten als tekst terug; maak er altijd een leesbare melding van. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Onbekende fout";
}

