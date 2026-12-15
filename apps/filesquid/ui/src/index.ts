/**
 * Public entry point of `@filesquid/ui`: API client, custom elements, theme helpers.
 * Distributions import from here and add their own views, tokens and labels.
 */
import { FsAppShell } from "./components/fs-app-shell";
import { FsBreadcrumb } from "./components/fs-breadcrumb";
import { FsDestinationPicker } from "./components/fs-destination-picker";
import { FsNewMenu } from "./components/fs-new-menu";
import { FsImportDialog } from "./components/fs-import-dialog";
import { FsJobsPanel } from "./components/fs-jobs-panel";
import { FsDriveView } from "./components/fs-drive-view";
import { FsSearchBar } from "./components/fs-search-bar";
import { FsFileBrowser } from "./components/fs-file-browser";
import { FsFilePreview } from "./components/fs-file-preview";
import { FsDetailsPanel } from "./components/fs-details-panel";
import { FsMetadataPanel } from "./components/fs-metadata-panel";
import { FsProvenancePanel } from "./components/fs-provenance-panel";
import { FsLogs } from "./components/fs-logs";
import { FsLogEntry } from "./components/fs-log-entry";
import { FsFilePanel } from "./components/fs-file-panel";
import { FsVersionsPanel } from "./components/fs-versions-panel";
import { FsHostIndicator } from "./components/fs-host-indicator";
import { FsLibraryDetail } from "./components/fs-library-detail";
import { FsFirstUse } from "./components/fs-first-use";
import { FsLibraryRebuild } from "./components/fs-library-rebuild";
import { FsLibraryRepair } from "./components/fs-library-repair";
import { FsLibraryStart } from "./components/fs-library-start";
import { FsMonitor } from "./components/fs-monitor";
import { FsNavTree } from "./components/fs-nav-tree";
import { FsOcflFindings } from "./components/fs-ocfl-findings";
import { FsNavigationView } from "./components/fs-navigation-view";
import { FsSettings } from "./components/fs-settings";
import { FsStates } from "./components/fs-states";
import { FsThemeControl } from "./components/fs-theme-control";

export { FsAppShell } from "./components/fs-app-shell";
export {
  NEW_EVENT,
  type ShellClient,
  type ShellOptions,
  type StorageSummary,
} from "./components/fs-app-shell";
export { FsThemeControl, type ThemeControlOptions } from "./components/fs-theme-control";
export {
  FsHostIndicator,
  HOST_EVENT,
  type HostClient,
  type HostIndicatorOptions,
} from "./components/fs-host-indicator";
export { icon, type IconName } from "./components/icons";
export { CONTROL_STYLE } from "./components/control-style";
export { CONTRACT_VERSION } from "./api/contract-version";
export {
  HOST_TYPES,
  describeHost,
  parseHostDescriptor,
  type HostDescriptor,
  type HostType,
  type HostView,
  type ServiceView,
} from "./host/descriptor";
export { FsMonitor, formatGiB, processCells } from "./components/fs-monitor";
export {
  ADMIN_ACCESS_EVENT,
  AdminAccessStore,
  accessAfter,
  offersLogs,
  offersMonitor,
  type AdminAccess,
  type AdminProbeClient,
} from "./components/admin-access";
export {
  FsOcflFindings,
  type FindingsClient,
  type FindingsOptions,
} from "./components/fs-ocfl-findings";
export { FsStates, RETRY_EVENT, type StatesOptions } from "./components/fs-states";
export { failureState, type ViewState, type ViewStateKind } from "./components/view-state";
export { FsNavTree, type NavTreeOptions } from "./components/fs-nav-tree";
export { FsBreadcrumb, type BreadcrumbOptions } from "./components/fs-breadcrumb";
export { FsFilePreview, type FilePreviewOptions } from "./components/fs-file-preview";
export {
  FsFileBrowser,
  type FileBrowserOptions,
  type FilePanel,
  type PanelFactory,
} from "./components/fs-file-browser";
export {
  FsDetailsPanel,
  type DetailsPanelOptions,
  type DetailsSource,
} from "./components/fs-details-panel";
export {
  FILE_PANEL_CLOSE_EVENT,
  FsFilePanel,
  type FilePanelOptions,
} from "./components/fs-file-panel";
export {
  FsMetadataPanel,
  METADATA_OPERATIONS,
  type MetadataPanelOptions,
} from "./components/fs-metadata-panel";
export { FsProvenancePanel, type ProvenancePanelOptions } from "./components/fs-provenance-panel";
export {
  ClientFactsSource,
  hasFileRecord,
  type FactsClient,
  type FactsSource,
  type FileFacts,
  type FileFactsAnswer,
  type ImportSummary,
  type RawName,
} from "./files/facts-source";
export {
  ClientProvenanceSource,
  NoFileHistoryError,
  HISTORY_PAGE_SIZE,
  type ExportedHistory,
  type HistoryPageOptions,
  type ProvenanceClient,
  type ProvenanceSource,
} from "./files/provenance-source";
export {
  MAX_HISTORY_PAGES,
  MAX_RECORD_NODES,
  OPERATION_KINDS,
  activityAttributes,
  activityRow,
  activityTime,
  activityViews,
  classifyAgent,
  kindWords,
  parseProvRecord,
  readAllHistory,
  type ActivityView,
  type AgentView,
  type AllHistory,
  type Attribute,
  type AttributeValue,
  type EntityRef,
  type HistoryEntry,
  type HistoryPage,
  type OperationKind,
  type ProvRecord,
} from "./files/provenance";
export {
  MAX_DIALOG_CANDIDATES,
  METADATA_DIALOG_STYLE,
  buildMetadataDialog,
  chooseProperty,
  keepTabInside,
  renderCandidates,
  type CandidateDescriber,
  type MetadataDialog,
  type MetadataDialogMode,
  type MetadataDialogParams,
} from "./components/metadata-dialog";
export {
  ClientMetadataSource,
  metadataFileId,
  type MetadataClient,
  type MetadataSource,
} from "./files/metadata-source";
export {
  DCTERMS_FILE_TERMS,
  MAX_STATEMENT_ROWS,
  MAX_STATEMENT_VALUE_BYTES,
  MAX_TERM_MATCHES,
  MAX_TERM_NAME_BYTES,
  TECHNICAL_PREFIXES,
  customKeyProblem,
  customNamespaces,
  dctermsDescription,
  descriptiveStatements,
  groupCandidates,
  matchingTerms,
  metadataCountText,
  statementRows,
  validTermName,
  valueProblem,
  type CandidateGroups,
  type FileStatements,
  type MetadataCommit,
  type MetadataRow,
  type MetadataStatement,
  type NamespaceRegistration,
  type Namespaces,
  type RegisteredCandidate,
  type StatementSource,
  type TermCandidate,
  type TermCandidates,
} from "./files/metadata";
export {
  FsVersionsPanel,
  VERSIONS_CLOSE_EVENT,
  type VersionsPanelOptions,
  type VersionsSource,
} from "./components/fs-versions-panel";
export {
  MAX_PROPERTY_ROWS,
  PROPERTY_TABLE_STYLE,
  PropertyTable,
  type PropertyTableOptions,
  type PropertyTableState,
} from "./components/property-table";
export { MAX_LABEL_BYTES, labelProblem } from "./components/version-restore-dialog";
export {
  buildLabelDialog,
  labelChange,
  type LabelChange,
  type LabelDialogParams,
} from "./components/version-label-dialog";
export { saveFileToDevice } from "./components/save-file";
export {
  ClientDownloadSource,
  DESKTOP_ANSWER_CAP,
  MAX_DOWNLOAD_READS,
  RANGE_CHUNK,
  type DownloadClient,
  type DownloadSource,
} from "./files/download-source";
export {
  ClientHistorySource,
  type FileHistory,
  type FileHistoryEntry,
  type FileHistorySize,
  type HistoryClient,
  type HistorySource,
  type ObjectVersions,
  type VersionRecord,
} from "./files/history-source";
export * from "./files/versions";
export * from "./files/details";
export { bindFilePanel, panelSource, type FilePanelRouteOptions } from "./app/file-panel-route";
export type { FileLayout } from "./components/file-list";
export type { WriteOperation } from "./components/file-browser-writes";
export * from "./files/model";
export {
  ClientFileSource,
  type FileClient,
  type FileSource,
  type RestoreOptions,
  type SourceOptions,
} from "./files/source";
export { MemoryFileSource, type MemoryFile, type MemoryOptions } from "./files/memory-source";
export { MediaHandleController, MAX_REMINTS, type MediaState } from "./files/media-handle";
export { columnsFor, revealScrollTop, visibleWindow } from "./files/window";
export { listKeyTarget } from "./files/keys";
export { uploadName, uploadFiles, uploadTarget, moveTarget, MAX_UPLOAD_FILES } from "./files/ops";
export {
  builtInRenderers,
  pickRenderer,
  type PreviewContext,
  type PreviewRenderer,
} from "./files/preview";
export { treeKeyAction, type KeyItem, type TreeKeyAction } from "./components/nav-tree-keys";
export {
  TREE_OVERSCAN,
  treeWindow,
  type TreeBand,
  type TreeWindowInput,
  type TreeWindowRange,
} from "./components/nav-tree-window";
export { TREE_ROW_REM, domViewport, type TreeViewport } from "./components/nav-tree-viewport";
export {
  EMPTY_NAVIGATION_PREFERENCES,
  KIND_LABEL,
  MAX_COLLAPSED,
  MAX_DEPTH,
  MAX_HANDLE_BYTES,
  MAX_LEVEL_NODES,
  MAX_LIBRARIES,
  MAX_PAGES,
  MAX_PINNED,
  MAX_SECTIONS,
  NAVIGATION_KINDS,
  PINNED_SECTION,
  breadcrumbItems,
  isHandle,
  isNotFound,
  moveSection,
  navigationHref,
  nodeName,
  readStoredPreferences,
  sectionOrder,
  serializeNavigationPreferences,
  unavailableName,
  withMember,
  type BreadcrumbItem,
  type NavigationChange,
  type NavigationKind,
  type NavigationNode,
  type NavigationPage,
  type NavigationPreferences,
  type NavigationSource,
  type PinnedDestination,
  type StoredPreferences,
} from "./navigation/model";
export {
  readLevel,
  readNavigation,
  readPins,
  type NavigationData,
  type NavigationLevel,
  type ResolvedPin,
} from "./navigation/loader";
export {
  NAVIGATION_STORAGE_KEY,
  NavigationStore,
  createNavigationStore,
  sharedNavigationStore,
  type NavigationEnvironment,
} from "./navigation/store";
export { MemoryNavigationSource, type FixtureNode } from "./navigation/source";
export { ClientNavigationSource, type NavigationClient } from "./navigation/client-source";
export {
  FsDriveView,
  type DriveViewOptions,
  type SearchRequest,
  type ZipDownload,
} from "./components/fs-drive-view";
export { FsSearchBar, type SearchBarOptions, type SearchFolder } from "./components/fs-search-bar";
export {
  MAX_CHIPS,
  MAX_QUERY_BYTES,
  MAX_QUERY_TERMS,
  OPERATORS_ON_HOST,
  SUGGESTED_FILES,
  addChip,
  chipLabel,
  composeQuery,
  parseQuery,
  refusalOf,
  removeChip,
  zoneOf,
  type SearchChip,
  type SearchRefusal,
} from "./search/model";
export { ClientSearchSource, type SearchQuery, type SearchSource } from "./search/source";
export { MemorySearchSource } from "./search/memory-source";
export {
  cachedLibraryScope,
  firstLibraryScope,
  type LibraryScope,
} from "./navigation/library-scope";
export { SEARCH_ROUTE_PREFIX, parseSearchHash, searchHash } from "./app/routes";
export {
  FsDestinationPicker,
  type DestinationChoice,
  type DestinationPickerOptions,
} from "./components/fs-destination-picker";
export {
  FsNewMenu,
  NEW_ACTION_EVENT,
  type NewAction,
  type NewMenuOptions,
} from "./components/fs-new-menu";
export {
  FsImportDialog,
  IMPORT_STARTED_EVENT,
  type ImportDialogOptions,
  type ImportRequest,
} from "./components/fs-import-dialog";
export { FsJobsPanel, type JobsPanelOptions } from "./components/fs-jobs-panel";
export {
  mountImports,
  type ImportRouteOptions,
  type MountedImports,
  type UploadClient,
} from "./app/import-route";
export { ClientImportSource, type ImportClient } from "./imports/client-source";
export { ClientJobSource, type JobClient } from "./imports/jobs-source";
export { JobsStore, type JobEntry, type JobsStoreOptions } from "./imports/jobs-store";
export { NamedDestinations, type DestinationLookup } from "./imports/directory";
export {
  DESTINATION_ROUTE,
  clientDestinationLookup,
  parseResolvedDestination,
  type DestinationClient,
} from "./imports/destination-source";
export { MemoryImportSource, MemoryJobSource } from "./imports/memory-source";
export {
  DestinationRequiredError,
  DestinationUnresolvedError,
  fileRefusal,
  importFailure,
  type ImportStep,
} from "./imports/failure";
export {
  allowedControls,
  destinationFolder,
  destinationText,
  itemStatus,
  jobPhase,
  numberedName,
  pathSuffixRange,
  shownItems,
  summariseItems,
  type DestinationDirectory,
  type ImportPlan,
  type ImportSource,
  type ImportSourceKind,
  type ItemSummary,
  type JobChange,
  type JobControls,
  type JobItem,
  type JobPhase,
  type JobSource,
  type JobView,
  type PlanAnswer,
  type PlanItem,
  type PlanRequest,
  type ResolvedDestination,
} from "./imports/model";
export { FILTER_EVENT } from "./components/fs-app-shell";
export { DriveList, type DriveItem, type DriveLayout } from "./components/drive-list";
export { Selection, MAX_SELECTED, type SelectionState } from "./drive/selection";
export {
  ZIP_MAX_BYTES,
  ZIP_MAX_FILES,
  driveRow,
  nextSort,
  relativeTime as driveRelativeTime,
  scopeText,
  zipCheck,
  type DriveRow,
  type ViewQuery,
} from "./drive/model";
export { ClientViewSource, type ViewSource } from "./drive/source";
export { singleOpenLibrary } from "./drive/library";
export { MemoryViewSource } from "./drive/memory-source";
export {
  CrossLibraryMoveError,
  DestinationUnavailableError,
  DriveActions,
  UnavailableActionError,
  canAct,
} from "./drive/actions";
export { DEFAULT_PREFERENCES, parsePreferences, type UserPreferences } from "./preferences/model";
export {
  ClientPreferencesSource,
  MemoryPreferencesSource,
  type PreferencesSource,
} from "./preferences/source";
export { PreferencesService, type PreferencesMode } from "./preferences/service";
export { bindDriveRoute, firstLibrary, type DriveRouteOptions } from "./app/drive-route";
export { bindStorage, readStorage, type StorageClient } from "./app/storage-route";
export {
  MAX_CHANGE_PARENTS,
  MAX_PAGE_NODES,
  parseNavigationChange,
  parseNavigationPage,
} from "./navigation/contract";
export { FsNavigationView, type NavigationViewOptions } from "./components/fs-navigation-view";
export { HOST_STATEMENT_STYLE, buildHostStatement } from "./components/host-statement";
export { FsSettings, type SettingsClient, type SettingsOptions } from "./components/fs-settings";
export { FsLibraryStart } from "./components/fs-library-start";
export { FsLibraryDetail } from "./components/fs-library-detail";
export { FsLibraryRepair, type RepairPageOptions } from "./components/fs-library-repair";
export {
  FsLibraryRebuild,
  MAX_REFRESHES,
  type RebuildPageOptions,
} from "./components/fs-library-rebuild";
export {
  FIRST_USE_CANCEL_EVENT,
  FIRST_USE_DONE_EVENT,
  FsFirstUse,
  type FirstUseDone,
} from "./components/fs-first-use";
export { REBUILD_REFRESH_MS, type LibraryPageOptions } from "./components/library-parts";
export { bindLibraryRoute } from "./app/library-route";
export { redirectToFirstUse } from "./app/first-use-route";
export * from "./libraries/model";
export {
  ClientLibrarySource,
  MAX_RETAINED_COMMANDS,
  type LibraryClient,
} from "./libraries/client-source";
export {
  ClientRebuildJobSource,
  type RebuildJobClient,
  type RebuildJobSource,
  type JobWatchEvent,
} from "./libraries/job-source";
export {
  jobChip,
  openedWhen,
  progressFraction,
  rebuildProgressText,
  rebuildSummary,
  recentMeta,
  freeSpaceText,
  type Chip,
  type ChipTone,
} from "./libraries/format";
export {
  parseCollection,
  parseJobControl,
  parseJobSummary,
  parseJobView,
  parseLibraryFacts,
  parseLibraryView,
  parseRebuildJob,
  parseLocationChoice,
  parseRebuildReport,
  parseRecentLibraries,
  parseRepairAnswer,
  parseRepairCandidates,
  parseSnapshotCopyReport,
} from "./libraries/contract";
export { libraryFailure, type Failure, type LibraryAction } from "./libraries/errors";
export { LibraryRegistry } from "./libraries/registry";
export { deviceStorage, type DeviceStorage } from "./app/device-storage";
export type { MonitorClient, MonitorOptions, TokenStore } from "./components/fs-monitor";
export {
  ClientAggregateDeletionSource,
  DELETION_PREVIEW_OTHERS_CAP,
  parseDeletionPreview,
  type AggregateDeletionClient,
  type AggregateDeletionSource,
  type DeleteAggregateOptions,
  type DeletionPreview,
  type DeletionPreviewOptions,
  type OtherAggregateRef,
  type RecentlyDeletedCommandOutcome,
} from "./drive/deletion-source";
export { moveFailureText } from "./files/ops";
export * from "./api/client";
export {
  commandEnvelope,
  commandOutcome,
  conflictOutcome,
  isCommitted,
  newOperationId,
  parseContentRange,
  rangeHeader,
  type ByteRange,
  type CommandEnvelope,
  type CommandOutcome,
  type CommandOutcomeKind,
  type ContentRange,
  type EnvelopeInput,
  type PortError,
} from "./api/commands";
export { createHostClient, DESKTOP_EVENT, LAUNCH_TOKEN_GLOBAL, launchToken } from "./api/host";
export {
  ALL_FILES_ROUTE,
  LOGS_ROUTE,
  MONITOR_ROUTE,
  NAVIGATION_ROUTE_PREFIX,
  RECENT_ROUTE,
  RECENTLY_DELETED_ROUTE,
  SETTINGS_ROUTE,
  bindFilesRoute,
  bindMonitorRoute,
  bindNavigationRoute,
  bindSettingsRoute,
  logsHash,
  memoryTokenStore,
  parseLogsHash,
  parseNavigationHash,
  type FilePanelSources,
  type FilesRouteOptions,
  type LogsFilter,
  type NavigationRouteOptions,
  type RouteHost,
} from "./app/routes";
export { bindLogsRoute, type LogsRouteOptions } from "./app/logs-route";
export {
  FsLogs,
  LOGS_FOOTER_EVENT,
  LOGS_SELECT_EVENT,
  type LogsViewOptions,
} from "./components/fs-logs";
export { FsLogEntry, LOG_ENTRY_CLOSE_EVENT, type LogEntryOptions } from "./components/fs-log-entry";
export { PANEL_WIDE } from "./components/panel-slot";
export { ClientLogsSource, type LogsClient, type LogsSource } from "./logs/source";
export {
  DEFAULT_RANGE,
  DENIED_OPERATION,
  EMPTY_FILTER,
  PAGE_SIZE as LOGS_PAGE_SIZE,
  classifySearch,
  detailRows as logDetailRows,
  exportQuery,
  journalQuery,
  matchesFilter,
  rowView as logRowView,
  viewProvenanceTarget,
  type LogsFilterState,
  type LogsLibrary,
} from "./logs/model";
export {
  ClientEventQueue,
  type ClientEventInput,
  type QueueOptions,
  type QueueStats,
} from "./clientevents/queue";
export {
  IndexedDbEventStore,
  StoreRefusedError,
  UnavailableEventStore,
  type EventStore,
  type StoredEvent,
} from "./clientevents/store";
export { installConsoleCapture, queueLog } from "./clientevents/console";
export {
  startClientEvents,
  type ClientEvents,
  type ClientEventsOptions,
} from "./clientevents/start";
export { openFileHash, parseOpenRequest, type OpenRequest, type PanelTabId } from "./files/model";
export {
  accessibilityViolations,
  accessibleName,
  type A11yRule,
  type A11yViolation,
} from "./a11y/audit";
export { deepActiveElement, focusElement, recoverFocus, replaceKeepingFocus } from "./a11y/focus";
export {
  DEFAULT_LOCALE,
  applyLocale,
  resolveLocale,
  type Locale,
  type TextDirection,
} from "./a11y/locale";
export { REDUCED_MOTION_QUERY, prefersReducedMotion, type MotionEnvironment } from "./a11y/motion";
export { A11Y_STYLE } from "./components/a11y-style";
export { denialLabel, reasonLabel, type DenialText } from "./components/denial";
export { logoSource, type Distribution, type DistributionLogo } from "./distribution";
export * from "./theme/index";
export {
  DARK_SCHEME_QUERY,
  ThemeStore,
  createThemeStore,
  type ThemeEnvironment,
  type ThemeMedia,
  type ThemeStorage,
} from "./theme/theme-store";

/**
 * Register every FileSquid custom element once. Safe to call repeatedly. Elements that other
 * elements create (the theme control, the states element) are defined first.
 */
export function defineElements(): void {
  if (!customElements.get("fs-theme-control")) {
    customElements.define("fs-theme-control", FsThemeControl);
  }
  if (!customElements.get("fs-states")) customElements.define("fs-states", FsStates);
  if (!customElements.get("fs-nav-tree")) customElements.define("fs-nav-tree", FsNavTree);
  if (!customElements.get("fs-breadcrumb")) customElements.define("fs-breadcrumb", FsBreadcrumb);
  if (!customElements.get("fs-navigation-view")) {
    customElements.define("fs-navigation-view", FsNavigationView);
  }
  if (!customElements.get("fs-file-preview")) {
    customElements.define("fs-file-preview", FsFilePreview);
  }
  if (!customElements.get("fs-file-browser")) {
    customElements.define("fs-file-browser", FsFileBrowser);
  }
  if (!customElements.get("fs-destination-picker")) {
    customElements.define("fs-destination-picker", FsDestinationPicker);
  }
  if (!customElements.get("fs-drive-view")) customElements.define("fs-drive-view", FsDriveView);
  if (!customElements.get("fs-new-menu")) customElements.define("fs-new-menu", FsNewMenu);
  if (!customElements.get("fs-import-dialog")) {
    customElements.define("fs-import-dialog", FsImportDialog);
  }
  if (!customElements.get("fs-jobs-panel")) customElements.define("fs-jobs-panel", FsJobsPanel);
  if (!customElements.get("fs-search-bar")) customElements.define("fs-search-bar", FsSearchBar);
  if (!customElements.get("fs-details-panel")) {
    customElements.define("fs-details-panel", FsDetailsPanel);
  }
  if (!customElements.get("fs-metadata-panel")) {
    customElements.define("fs-metadata-panel", FsMetadataPanel);
  }
  if (!customElements.get("fs-provenance-panel")) {
    customElements.define("fs-provenance-panel", FsProvenancePanel);
  }
  if (!customElements.get("fs-versions-panel")) {
    customElements.define("fs-versions-panel", FsVersionsPanel);
  }
  if (!customElements.get("fs-log-entry")) customElements.define("fs-log-entry", FsLogEntry);
  if (!customElements.get("fs-logs")) customElements.define("fs-logs", FsLogs);
  if (!customElements.get("fs-file-panel")) customElements.define("fs-file-panel", FsFilePanel);
  if (!customElements.get("fs-host-indicator")) {
    customElements.define("fs-host-indicator", FsHostIndicator);
  }
  if (!customElements.get("fs-settings")) customElements.define("fs-settings", FsSettings);
  if (!customElements.get("fs-library-start")) {
    customElements.define("fs-library-start", FsLibraryStart);
  }
  if (!customElements.get("fs-library-detail")) {
    customElements.define("fs-library-detail", FsLibraryDetail);
  }
  if (!customElements.get("fs-library-repair")) {
    customElements.define("fs-library-repair", FsLibraryRepair);
  }
  if (!customElements.get("fs-library-rebuild")) {
    customElements.define("fs-library-rebuild", FsLibraryRebuild);
  }
  if (!customElements.get("fs-first-use")) customElements.define("fs-first-use", FsFirstUse);
  if (!customElements.get("fs-app-shell")) customElements.define("fs-app-shell", FsAppShell);
  if (!customElements.get("fs-ocfl-findings")) {
    customElements.define("fs-ocfl-findings", FsOcflFindings);
  }
  if (!customElements.get("fs-monitor")) customElements.define("fs-monitor", FsMonitor);
}
