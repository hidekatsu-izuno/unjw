//! One ordered registry for the CLI, native dependency discovery and the
//! const-evaluated launcher. Only the selected function pointers survive
//! in an application, including in debug builds of the launcher.
#[cfg(feature = "compiler")]
mod registry;
use super::*;
use super::{http, regex, url};
#[cfg(feature = "compiler")]
pub(super) use registry::Contract;

const fn groups<T: 'static>() -> [&'static [Service<T>]; 6] {
    [
        shared(),
        management::services(),
        image_io::services(),
        regex::services(),
        structured::services(),
        base::services(),
    ]
}

pub(in crate::runtime_cli) const SERVICE_COUNT: usize = {
    let groups = groups::<()>();
    let (mut i, mut n) = (0, 0);
    while i < groups.len() {
        n += groups[i].len();
        i += 1;
    }
    n
};

pub(in crate::runtime_cli) fn all<T: 'static>() -> impl Iterator<Item = Register<T>> {
    groups().into_iter().flatten().map(|g| g.register)
}

pub(in crate::runtime_cli) type Selected<T> = [Option<Register<T>>; SERVICE_COUNT];

pub(in crate::runtime_cli) const fn select<T: 'static>(plan: &[u8], offset: usize) -> Selected<T> {
    let groups = groups::<T>();
    let mut selected = [None; SERVICE_COUNT];
    let (mut g, mut slot) = (0, 0);
    while g < groups.len() {
        let mut i = 0;
        while i < groups[g].len() {
            if plan[offset + slot] != 0 {
                selected[slot] = Some(groups[g][i].register);
            }
            i += 1;
            slot += 1;
        }
        g += 1;
    }
    selected
}

const fn shared<T: 'static>() -> &'static [Service<T>] {
    &[
        service!(
            [
                ServletContextualRequestBean,
                ServletRequestActive,
                ServletRequestControl
            ],
            |l, r, _, e| request_context::link(l, r, e)
        ),
        service!([ComparePrimitiveArrays], |l, _, _, _| {
            array_order::link_compare(l)
        }),
        service!(
            [
                ComputeFinish,
                FillByteStride,
                FilterBytes,
                HashPrimitiveArray,
                IntSetScan,
                MaxIntFrequency,
                ParallelIntArray,
                ParallelIntDot,
                ParallelIntMap,
                ParallelIntSum,
                ParallelMatrix,
                ParallelSortPrimitiveArray,
                SearchChars,
                SortLongArray,
                SortPrimitiveArray,
                StageArrayFromMemory,
                StageArrayToMemory,
                ThreadComputeJoin,
                ThreadRangeSubmit,
                ThreadReduce,
                TimedIntRange,
                TimedParallelIntArray,
                TimedParallelIntDot,
                TimedParallelIntMap,
                TimedParallelIntSum,
                TimedParallelMatrix
            ],
            |l, r, _, _| array_order::link(l, r)
        ),
        service!(
            [DecodeObjectArrayBlock, EncodeObjectArrayBlock],
            |l, _, _, _| array_wire::link(l)
        ),
        service!(
            [
                InetAddressCreate,
                InetAddressLocalHostName,
                InetAddressLookupAll,
                InetAddressLookupEntry,
                InetAddressReachable,
                InetAddressReverseName,
                InetAddressText,
                InetResolverLookup,
                InetResolverPolicy,
                InetResolverReverse,
                NetworkInterfaceProperty,
                NetworkInterfaceSnapshot
            ],
            |l, r, _, _| http::link_network(l, r)
        ),
        service!(
            [
                RestCacheParse,
                RestCacheText
            ],
            |l, _, _, _| unjw_rest::cache::link(l)
        ),
        service!(
            [
                RestCookieParse,
                RestCookieText,
                RestRequestValues
            ],
            |l, _, _, _| unjw_rest::cookie::link(l)
        ),
        service!(
            [
                RestEvents,
                RestRetry
            ],
            |l, _, _, _| unjw_rest::events::link(l)
        ),
        service!(
            [
                RestMultipart
            ],
            |l, _, _, _| http::rest_multipart::link(l)
        ),
        service!(
            [
                HttpHeadersEqual,
                HttpHeadersHash,
                HttpHeadersText
            ],
            |l, _, _, _| http::headers::link_values(l)
        ),
        service!(
            [
                HttpReceiving,
                HttpTaskAborted,
                InterruptHttp,
                PollHttp,
                ReleaseHttp
            ],
            |l, r, _, _| http::asynchronous::link_pending(l, r)
        ),
        service!(
            [
                AbortWebSocket,
                ActivateWebSocketFrames,
                PollWebSocketWithClient,
                PollWebSocketWrite,
                StopWebSocketOpening
            ],
            |l, r, _, _| http::websocket::link_pending(l, r)
        ),
        service!(
            [
                AbortHttpResponse,
                AcceptHttpPush,
                ActivateHttp,
                AddHttpHeaderValues,
                BuildHttpRequestHeaders,
                CancelHttpResponse,
                CheckHttpDownloadDirectory,
                ConfigureHttpUrlOutput,
                HttpUrlSession,
                ConfigureHttpUrlTls,
                CopyHttpRequestViews,
                EncodeUtf8,
                FinishHttpHeaders,
                FirstHttpHeader,
                HttpBodyControl,
                HttpBodyFailure,
                HttpBufferSize,
                HttpClientTasks,
                HttpCookieOperation,
                HttpCookieStoreOperation,
                HttpDefaultProxy,
                HttpDownloadFilename,
                HttpFlowBuffer,
                HttpFlowSignal,
                HttpHeaderEntries,
                HttpHeaderFirstValue,
                HttpHeaderSnapshot,
                HttpMethodError,
                HttpResponseCharsetForRelease,
                HttpResponseCharsetLabel,
                HttpUrlAuthRetry,
                HttpUrlAuthWithCookieStreaming,
                HttpUrlAuthenticatedProxy,
                HttpUrlConnectionBody,
                HttpUrlConnectionIndexedHeader,
                HttpUrlConnectionNumber,
                HttpUrlConnectionText,
                HttpUrlIfModifiedSince,
                HttpUrlOutputControl,
                HttpUrlRedirectLimit,
                HttpUrlSocksProxy,
                HttpUrlTunnelChallenge,
                IncludeHttpExceptionDetails,
                InitializeHttpHeaders,
                NewHttpCookieStore,
                NewHttpHeaders,
                NewHttpUrlAuthCache,
                NewHttpUrlConnection,
                OpenHttpUrlCookieOutput,
                PrepareHttp,
                PrepareHttpPush,
                PrepareHttpUrlAuth,
                ReadHttpBody,
                ReadHttpBodyArray,
                ReplyWebSocketClose,
                RequestHttpResponse,
                RequestWebSocketFrames,
                SendHttpWithClient,
                SetHttpRequestHeader,
                SetWebSocketIdle,
                SkipHttpBody,
                StartWebSocketWithCookies,
                StartWebSocketWrite,
                SubscribeHttpResponse,
                SubscribeManagedHttpResponse,
                WebSocketFrameState,
                WriteHttpRequestHeader,
                WriteHttpUrlOutput
            ],
            |l, r, _, _| http::link(l, r)
        ),
        service!(
            [
                ServletCookieAttribute,
                ServletCookieAttributeKeysEqual,
                ServletCookieEquals,
                ServletCookieHash,
                ServletCookieName,
                ServletCookieSetAttribute
            ],
            |l, _, _, _| servlet_cookie::link(l)
        ),
        service!(
            [
                AccessFlagQuery,
                ArchiveSignerFilter,
                AvailableProcessors,
                CharacterCodePoint,
                CharacterName,
                CharacterProperty,
                CompareRuntimeVersions,
                HeapFreeMemory,
                HeapMaxMemory,
                HeapTotalMemory,
                IdentifierFlags,
                JaxpAccessDefaults,
                JaxpSchemaDefaults,
                MathAtan2,
                MathCos,
                MathFmaDouble,
                MathFmaFloat,
                MathHypot,
                MathPow,
                MathRemainder,
                MathScaleDouble,
                MathScaleFloat,
                MathSin,
                MathUnary,
                #[cfg(feature = "native-access")]
                NativeClose,
                #[cfg(feature = "native-access")]
                NativeDowncall,
                #[cfg(feature = "native-access")]
                NativeFind,
                #[cfg(feature = "native-access")]
                NativeInvoke,
                NativeLibrary,
                #[cfg(feature = "native-access")]
                NativeLoader,
                #[cfg(feature = "native-access")]
                NativeOpen,
                #[cfg(feature = "native-access")]
                NativeWarning,
                ParseRuntimeVersion,
                RandomGaussianScale,
                RandomGrid,
                RandomInitialSeed,
                RandomSample,
                SecurityProperty,
                SecurityPropertyChanged,
                SecurityProviderOrder,
                ServiceProviderNameError,
                SetSystemProperty,
                SourceNameCheck,
                StartupProperty,
                StrictAtan2,
                StrictCos,
                StrictHypot,
                StrictPow,
                StrictSin,
                StrictUnary,
                SystemEnvironment,
                SystemEnvironmentPresent,
                SystemEnvironmentSnapshot,
                SystemLineSeparator,
                SystemPropertiesMap,
                SystemPropertiesSnapshot,
                SystemProperty,
                UnicodeBlockName,
                UnicodeScriptName
            ],
            |l, r, _, _| language::link(l, r)
        ),
        service!(
            [
                CredentialPermissionImplies,
                CredentialPermissionOpen,
                CredentialPermissionPart
            ],
            |l, _, _, _| credential_permission::link(l)
        ),
        service!([PropertyPermissionActions], |l, _, _, _| {
            property_permission::link(l)
        }),
        service!([DocFlavorText], |l, _, _, _| unjw_awt::link_print(l)),
        service!([JndiLdap], |l, _, _, _| jndildap::link(l)),
        service!([IppPrinter, IppSubmit], |l, _, _, _| ipp::link(l)),
        service!([MidiHeader], |l, _, _, _| midi_file::link_header(l)),
        service!([MidiTrack], |l, _, _, _| midi_file::link_track(l)),
        service!([MidiPacket], |l, _, _, _| midi_file::link_packet(l)),
        service!([SampledInspect], |l, _, _, _| sampled::link_inspect(l)),
        service!([SampledEncode], |l, _, _, _| sampled::link_encode(l)),
        service!([SampledConvert], |l, _, _, _| sampled::link_convert(l)),
        service!([SampledResample], |l, _, _, _| sampled::link_resample(l)),
        service!([JndiName], |l, _, _, _| jndiname::link(l)),
        service!(
            [
                SocketPermissionImplies,
                SocketPermissionOpen,
                UrlPermissionImplies,
                UrlPermissionOpen
            ],
            |l, _, _, _| socket_permission::link(l)
        ),
        service!(
            [FinalizerOwner, FinalizerPoll, FinalizerRegister],
            |l, r, _, _| crate::runtime_cli::finalization::link_archive(l, r)
        ),
        service!(
            [
                ZipAdler32,
                ZipCodecControl,
                ZipCodecDictionary,
                ZipCodecError,
                ZipCodecOpen,
                ZipCodecStep,
                ZipCrc32c,
                ZipDataDescriptor,
                ZipDecodeText,
                ZipEncodeText,
                ZipEntryCrc,
                ZipExtraTimes,
                ZipInflateClose,
                ZipInflateOpen,
                ZipInflateStep,
                ZipLocalHeader,
                ZipLocalSizes
            ],
            |l, r, _, _| zip_input::link(l, move |state| &r(state).zip_inflaters)
        ),
        service!(
            [
                JarManifestFold,
                JarManifestNext,
                JarManifestPush,
                JarManifestRead
            ],
            |l, _, _, _| jar_manifest::link(l)
        ),
        service!(
            [CompareModuleVersions, HashModuleVersion, IsModuleVersion],
            |l, _, _, _| module_descriptor::link_version(l)
        ),
        service!(
            [ModuleDescriptorText, ReadModuleDescriptor],
            |l, _, _, _| module_descriptor::link_read(l)
        ),
        service!(
            [ModuleDescriptorDirectives, ModuleDescriptorNames],
            |l, _, _, _| module_descriptor::link_names(l)
        ),
        service!(
            [
                ClassLookupParts,
                ClassNameParts,
                JakartaAlias,
                PlatformClassExists
            ],
            |l, _, _, _| class_name::link(l)
        ),
        service!(
            [
                AccessLinkedBuiltinField,
                CallProxyMethod,
                ReadLinkedMethodMetadata,
                RegisterLinkedField,
                RegisterProxyExecutable,
                RegisterProxyMethod,
                RegisterReflectionMetadata,
                RegisterReflectionObject,
                RegisterSyntheticMethod,
                ResolveConstructorInvocation,
                ResolveFieldStorage,
                ResolveMethodInvocation
            ],
            |l, r, _, _| array_classes::link_reflection(l, r)
        ),
        service!(
            [
                ReadLoaderPackageNames,
                ReadOriginModuleDescriptor,
                RegisterLoaderPackageName,
                RegisterOriginModuleDescriptor
            ],
            |l, r, _, _| array_classes::link_packages(l, r)
        ),
        service!(
            [
                InternLambdaProxyClass,
                InternProxyClass,
                ReadProxyExecutables,
                ReadProxyInterfaces,
                RegisterHandleProxy,
                RegisterProxyExecutables,
                RegisterProxyFields
            ],
            |l, r, _, _| array_classes::link_proxies(l, r)
        ),
        service!(
            [
                ArrayIdentityHash,
                InternBuiltinClass,
                InternPrimitiveClass,
                PublishSharedObject,
                ReadArrayClass,
                ReadLocalProxyIndex,
                ReadTransferredObjectClass,
                RegisterArrayClass,
                RegisterClassHierarchy,
                RegisteredClassAssignable,
                TransferredObjectAssignable
            ],
            |l, r, _, _| array_classes::link_classes(l, r)
        ),
        service!(
            [
                AbstractMapView,
                PublishStandardStream,
                ReadDefinedObjectClass,
                RegisterDefinedObjectClass
            ],
            |l, r, _, _| array_classes::link_views(l, r)
        ),
        service!([SystemInputClose, SystemInputRead] command [SystemInputRead], |l, r, w, _| stdin::link(l, r, w)),
        service!(
            [DesiredAssertionStatus, UpdateAssertionStatus],
            |l, r, _, _| assertions::link(l, r)
        ),
        service!(
            [
                RestUriTransform
            ],
            |l, _, _, _| uri::link_rest(l)
        ),
        service!(
            [
                FileUriPath,
                RmiEndpoint,
                UriAuthorityParts,
                UriCheckServer,
                UriCheckVersioned,
                UriCompare,
                UriComponent,
                UriDerivedComponent,
                UriDerivedPort,
                UriDerivedValue,
                UriPort,
                UriRelativize,
                UriServerParts,
                UriSpecificParts,
                UriTransform
            ],
            |l, _, _, _| uri::link(l)
        ),
        service!(
            [
                RmiDgcAck,
                RmiDgcActive,
                RmiDgcRegister,
                RmiDgcStream,
                RmiDgcTls,
                RmiInvokeTracked,
                RmiListenWritable,
                RmiLookup,
                RmiRefParts,
                RmiRefToken,
                RmiRegistryAck,
                RmiRegistryBind,
                RmiRegistryCall,
                RmiRegistryList,
                RmiStop
            ],
            |l, r, _, _| rmi::link(l, r)
        ),
        service!(
            [
                BootUrlParse,
                DirectoryLookupName,
                FileUrlMetadata,
                JarLoaderResource,
                JarUrlParts,
                JarUrlResolve,
                MountedDirectoryResource,
                MountedJarResource,
                UrlConstructPartsWithHandler,
                UrlHandlerParse,
                UrlHandlerStart,
                UrlMimeInit,
                UrlModifiedDate,
                UrlParse,
                UrlPort,
                UrlText
            ],
            |l, r, _, _| url::link(l, r)
        ),
        service!(
            [
                AlternateBundleName,
                AvailableLocales,
                BundleAccessError,
                BundleCandidates,
                BundleCandidates8,
                BundleName,
                CurrencyCodeInfo,
                CurrencyCodes,
                CurrencyRegion,
                CurrencyText,
                JstlFormattingLocale,
                LocaleBuilderBuild,
                LocaleBuilderNew,
                LocaleBuilderUpdate,
                LocaleCaseFold,
                LocaleDisplayNamePart,
                LocaleExtensionKeyMask,
                LocaleExtensionKeys,
                LocaleExtensionValue,
                LocaleHash,
                LocaleInitialize,
                LocaleIsoCodes,
                LocaleIsoThree,
                LocaleLanguageTag,
                LocaleMatch,
                LocaleParseLanguageTag,
                LocaleRangeKeys,
                LocaleRangeNew,
                LocaleRangeParse,
                LocaleText,
                LocaleTimeZone,
                LocaleUnicodeNames,
                LocaleWeek,
                TextFormatLocales,
                TextSpiCandidates,
                TextSpiEnabled,
                TextSpiMerge
            ],
            |l, r, _, _| locale::link(l, r)
        ),
        service!(
            [ChangeStringCase, CharacterCase, CompareStringCase],
            |l, _, _, _| string_case::link(l)
        ),
        service!(
            [
                BidiCreate,
                BidiLine,
                BidiQuery,
                BidiReorder,
                BidiRequires,
                BidiText,
                Idn,
                NormalizeString,
                StringIndent,
                StringJavaLiteral,
                StringOffset,
                StringTranslateEscapes
            ],
            |l, _, _, _| string_text::link(l)
        ),
        service!([StringIntern], |l, r, _, _| string_intern::link(l, r)),
        service!([ReplaceSequence], |l, _, _, _| string_replace::link(l)),
        service!(
            [
                StringTokenizerDelimiters,
                StringTokenizerNew,
                StringTokenizerScan
            ],
            |l, _, _, _| string_tokenizer::link(l)
        ),
        service!([UuidGenerate, UuidParse, UuidRender], |l, _, _, _| {
            uuid::link(l)
        }),
        service!(
            [
                BreakChecksum,
                BreakDescription,
                BreakEqual,
                BreakLocales,
                BreakMove,
                BreakScan,
                BreakWindow
            ],
            |l, _, _, _| break_iterator::link(l)
        ),
        service!(
            [
                CollationCursorWithRules,
                CollationKey,
                CollationKeyBytes,
                CollationKeyWithRules,
                CollationMove,
                CollatorCompareWithRules,
                CollatorCompile,
                CollatorHash,
                CollatorLocales,
                CollatorProfile,
                CollatorRules,
                DirectoryListing
            ],
            |l, _, _, _| collator::link(l)
        ),
        service!(
            [
                ChoiceCompileChecked,
                ChoiceCount,
                ChoiceEqual,
                ChoiceFromArrays,
                ChoiceHash,
                ChoiceLabel,
                ChoiceLimit,
                ChoiceParse,
                ChoicePattern,
                ChoiceRender,
                CompactFormatCompile,
                DecimalFields,
                DecimalFormatCompile,
                DecimalFormatEqual,
                DecimalFormatParse,
                DecimalFormatSetting,
                DecimalFormatText,
                DecimalPattern,
                DecimalSymbolsChar,
                DecimalSymbolsClone,
                DecimalSymbolsCompare,
                DecimalSymbolsMeta,
                DecimalSymbolsNew,
                DecimalSymbolsText,
                FormatArgument,
                FormatMerge,
                FormatRange,
                FormatRuns,
                ListCreate,
                ListCustom,
                ListPattern,
                MessageCompile,
                MessageCompile8,
                MessageCounts,
                MessageDateState,
                MessageDefault,
                MessageList,
                MessageLiteralHash,
                MessageParse,
                MessageParseRange,
                MessagePatternSlots,
                MessageRender,
                MessageRenderAttributed,
                MessageShapeEqual,
                MessageSlot,
                MessageStep,
                MessageTemporal
            ],
            |l, r, _, _| message_format::link(l, r)
        ),
        service!(
            [
                FormatterCallback,
                FormatterCaseLocale,
                FormatterField,
                FormatterFinish,
                FormatterNext,
                FormatterStart,
                FormatterWrite,
                TemplateFormatCheck
            ],
            |l, r, _, _| formatter::link(l, r)
        ),
        service!(
            [
                DateCentury,
                DateDescribe,
                DateFields,
                DatePattern,
                DateStyle,
                DateSymbolsApply,
                DateSymbolsLoad,
                DateTranslate,
                DateZones,
                LegacyDateParse,
                LegacyZoneDisplayName,
                TimeDisplayName,
                ZoneDisplayName
            ],
            |l, r, _, _| date_format::link(l, r)
        ),
        service!(
            [
                SqlDateTimeCompose,
                SqlDateTimeParse,
                SqlDateTimeParts,
                SqlDateTimeText
            ],
            |l, r, _, _| unjw_jdbc::link_dates(
                l,
                r,
                calendar::legacy_date_parts,
                calendar::legacy_date_millis
            )
        ),
        service!(
            [
                CalendarBuilderApply,
                CalendarBuilderNew,
                CalendarBuilderSet,
                CalendarCompare,
                CalendarCopy,
                CalendarCopyZone,
                CalendarNameEntry,
                CalendarNames,
                CalendarNewZone,
                CalendarOp,
                CalendarSetZone,
                CalendarSync,
                CalendarText,
                DateComponent,
                DateCompose,
                DateGmt,
                DateParse,
                DateUpdate
            ],
            |l, r, _, _| calendar::link(l, r)
        ),
        service!(
            [ClassFileFindEntry, ClassFileNumber, ClassFileParseOptions, ClassFileText],
            |l, _, _, _| unjw_classfile::link_models(l)
        ),
        service!(
            [ClassFileFrameLocals, ClassFileLoadLocal, ClassFileStoreLocal],
            |l, _, _, _| unjw_classfile::link_frames(l)
        ),
        service!(
            [ComposeDescriptor, DeclarationPart, ParseDeclaration, SymbolicDescriptor],
            |l, _, _, _| unjw_classfile::link_descriptors(l)
        ),
        service!(
            [
                LegacyZoneCompare,
                LegacyZoneCopy,
                LegacyZoneId,
                LegacyZoneIds,
                LegacyZoneLocalOffset,
                LegacyZoneNew,
                LegacyZoneOffsetName,
                LegacyZoneOp,
                LegacyZoneSetDefault,
                SimpleZoneNew,
                SimpleZoneRule,
                SimpleZoneText,
                ZoneInfoText
            ],
            |l, r, _, _| legacy_time_zone::link(l, r)
        ),
        service!([ChronoOp, ShiftedDateFormat], |l, _, _, _| chrono::link(l)),
        service!(
            [
                DatesUntil,
                LocalDateFormat,
                LocalDateMessage,
                LocalDateOp,
                LocalDateParse,
                MonthDayFormat,
                MonthDayParse,
                PeriodBetween,
                StrictYearParse,
                WeekFieldOp,
                WeekProviderOp,
                WeekYearDays,
                YearFormat,
                YearMonthFormat,
                YearMonthParse,
                YearParse
            ],
            |l, r, _, _| local_date::link(l, move |s| date_format::default_zone(r(s)).zone)
        ),
        service!(
            [
                InitializePropertyBundle,
                PackedBundleEntries,
                PropertyBundleEntries,
                PropertyLoadChunk,
                PropertyLookup,
                PropertyStoreComment,
                PropertyStoreText
            ],
            |l, r, _, _| properties::link(l, r)
        ),
        service!([CheckSerialFilter, ParseSerialFilter], |l, _, _, _| {
            serial_filter::link(l)
        }),
        service!(
            [
                ProcessAction,
                ProcessArgument,
                ProcessAvailable,
                ProcessEnvironment,
                ProcessFind,
                ProcessIdentity,
                ProcessRead,
                ProcessStartRedirected,
                ProcessStartStage,
                ProcessStatus,
                ProcessWrite
            ],
            |l, r, _, _| process::link(l, r)
        ),
        service!(
            [
                CollectGarbage,
                PhantomReference,
                ReachabilityFence,
                SoftReference,
                WeakClear,
                WeakGet,
                WeakQueue,
                WeakReference,
                WeakTake
            ],
            |l, r, _, _| references::link(l, r)
        ),
        service!(
            [
                CommandLineTokenStep,
                CommandLineTokens,
                ReadCommandArguments
            ],
            |l, r, _, _| command_line::link(l, r)
        ),
        service!(
            [
                ExpandJavaCompilerClassPath,
                InferJavaCompilerBinaryName,
                JavaCompilerFileAt,
                JavaCompilerResolveServices,
                NewJavaCompilerArchiveCache,
                ReadJavaCompilerArchiveMember,
                SearchJavaCompilerFiles,
                SearchJavaCompilerFilesInModule
            ],
            |l, r, _, _| unjw_tools::link_file_manager(l, move |state| r(state))
        ),
        service!(
            [
                JavadocOption,
                JavadocTask,
                RunJavadoc
            ],
            |l, r, _, _| unjw_tools::link_documentation(l, move |state| r(state))
        ),
        service!(
            [
                ConfigureJavaModuleSources,
                NewJavaCompilerModuleTable,
                PathModuleEntry,
                PathModuleNames,
                PathModuleResource,
                ResetJavaCompilerModules,
                ResolveJavaCompilerModules,
                ScanModulePath
            ],
            |l, r, _, _| unjw_tools::link_modules(l, move |state| r(state))
        ),
        service!(
            [
                JavaCompilerOption
            ],
            |l, _, _, _| unjw_tools::link_options(l)
        ),
        service!(
            [
                AnalyzeJavaTask,
                CompileJavaTaskWithEncoding,
                JavaCompilationLevelError,
                JavaCompilationOutput,
                JavaCompilationOutputModule,
                JavaCompilationSourcePath,
                JavaCompilationTaskTarget,
                ReadJavaCompilerFile,
                RunJavaCompiler,
                ValidateJavaCompilationTask
            ],
            |l, r, _, _| compiler::link(l, r)
        ),
        service!(
            [
                CharsetDecoderDecode,
                CharsetDecoderStep,
                CharsetEncoderCanEncode,
                CharsetEncoderLegalReplacement,
                CharsetEncoderStep,
                CharsetKindFor,
                InputReaderBuffered,
                InputReaderFeed,
                InputReaderOpen,
                InputReaderPrepare,
                InputReaderRead,
                TextDecoderDiscardLine,
                TextDecoderLine,
                TextDecoderNew,
                Utf8DecoderNew,
                Utf8DecoderPush,
                Utf8DecoderRead
            ],
            |l, r, _, _| decoder::link(l, r)
        ),
        service!([FormUrlDecode, FormUrlEncode, JstlUrl], |l, r, _, _| {
            form_url::link(l, r)
        }),
        service!(
            [
                StreamTokenizerInfo,
                StreamTokenizerNew,
                StreamTokenizerNext,
                StreamTokenizerSet
            ],
            |l, _, _, _| stream_tokenizer::link(l)
        ),
        service!(
            [ElConfiguration],
            |l, r, _, _| filesystem::link_el_config(l, r)
        ),
        service!(
            [LoggingConfiguration],
            |l, r, _, _| filesystem::link_logging_config(l, r)
        ),
        service!(
            [RestConfiguration],
            |l, r, _, _| filesystem::link_rest_config(l, r)
        ),
        service!(
            [PreferencesChange, PreferencesEpoch, PreferencesRead],
            |l, r, _, _| filesystem::link_preferences(l, r)
        ),
        service!(
            [WatchAction, WatchCreate, WatchNext, WatchRegister],
            |l, r, _, _| filesystem::link_watch(l, r)
        ),
        service!(
            [
                CompareFilePaths,
                FilePathText,
                FilePermissionActions,
                FilePermissionContains,
                FilePermissionPath,
                NioMatcherCreate,
                NioMatcherMatches,
                NioPathNew,
                NioPathNumber,
                NioPathText,
                NioSchemeLowercase,
                PathReal
            ],
            |l, r, _, _| filesystem::link_paths(l, r)
        ),
        service!(
            [
                NioCheckAccess,
                NioOutputClose,
                NioOutputOpen,
                NioOutputWrite,
                PathCopy,
                PathLink,
                PathMove
            ],
            |l, r, _, _| filesystem::link_io(l, r)
        ),
        service!(
            [
                NioAsyncFileCancel,
                NioAsyncFilePollBuffer,
                NioAsyncFileSubmitBuffer,
                NioAsyncLockSubmit,
                NioChannelEmpty,
                NioChannelLock,
                NioChannelLockState,
                NioChannelMap,
                NioChannelState,
                NioChannelTransferBuffer,
                NioChannelTransferRange,
                NioMappedBits,
                NioMappedControl,
                NioMappedCopy,
                NioStandardChannel
            ],
            |l, r, w, _| filesystem::link_channel(l, r, w)
        ),
        service!(
            [
                DeleteFilesOnExit,
                DirectoryClose,
                DirectoryCreate,
                DirectoryNext,
                DirectoryOpen,
                FileTemporaryCreate,
                NioCreateEntry,
                NioTemporaryDirectory,
                NioTemporaryName,
                PathDelete,
                ReadSymbolicLink,
                RegisterFileDeletion
            ],
            |l, r, _, _| filesystem::link_directories(l, r)
        ),
        service!(
            [
                ZipOutputEndEntry,
                ZipOutputEntryTimed,
                ZipOutputFinishEntry,
                ZipOutputOpen,
                ZipPackTime,
                ZipUnpackTime
            ],
            |l, r, _, _| filesystem::link_output(l, r)
        ),
        service!(
            [
                FileAttributeValue,
                FileBasicNumber,
                FileBasicOpen,
                FileBasicPrincipal,
                FileBasicSetTimes,
                FileBasicTime,
                FileOwnerGet,
                FilePrincipalLookup,
                FilePrincipalSet,
                FileStoreNext,
                FileStoreOpen,
                FileStoreSpace,
                FileStoreText,
                FileStoreValue,
                FileTimeCompare,
                FileTimeConvert,
                FileTimeInstant,
                FileTimeString,
                FileUserNext,
                FileUserOpen,
                FileUserValue,
                FileUserWrite
            ],
            |l, r, _, _| filesystem::link_attributes(l, r)
        ),
        service!(
            [
                CloseHttpFile,
                HttpFileLength,
                OpenHttpFile,
                ReadHttpFileInto,
                RequestHttpFile
            ],
            |l, r, _, _| filesystem::link_http(l, r)
        ),
        service!(
            [FileAttribute, FileList, FileMutation, NioFileTest],
            |l, r, _, _| filesystem::link_files(l, r)
        ),
        service!(
            [
                ZipFsAliases,
                ZipFsChange,
                ZipFsCommit,
                ZipFsConfigure,
                ZipFsCopy,
                ZipFsFinish,
                ZipFsOutput,
                ZipFsPermissions,
                ZipFsPosition,
                ZipFsRelease,
                ZipFsSet,
                ZipFsTransfer,
                ZipFsUriPath
            ],
            |l, r, _, _| filesystem::zip_file::link_edit(l, r)
        ),
        service!(
            [
                JarFileSignerChains,
                JarFileVerifiedStream,
                JarInputSignerChains,
                JarInputSigningEntry,
                JarInputSigningStart,
                JarInputSigningUpdate
            ],
            |l, r, _, _| filesystem::zip_file::link_signed(l, r)
        ),
        service!(
            [
                BootJarCacheClear,
                JarUrlCacheGet,
                JarUrlCachePut,
                JarUrlLength,
                JarUrlLookup,
                JarUrlModified
            ],
            |l, r, _, _| filesystem::zip_file::link_urls(l, r)
        ),
        service!(
            [ResourceBytes, ResourceCopy, ResourceIndex, ResourceWindow],
            |l, r, _, _| resource_data::link(l, r)
        ),
        service!([ResourceZipOpen, ResourceZipOpenNested], |l, r, _, _| {
            filesystem::zip_file::link_packed(l, r)
        }),
        service!(
            [
                ZipFileArchiveSize,
                ZipFileClose,
                ZipFileComment,
                ZipFileEntryTimed,
                ZipFileLookup,
                ZipFileOpen,
                ZipFileOpenCharset,
                ZipFileRead,
                ZipFileStream,
                ZipFileStreamState
            ],
            |l, r, _, _| filesystem::zip_file::link_read(l, r)
        ),
        service!(
            [
                JarFileInfo,
                JarFileInfoModern,
                JarFileLookup,
                JarNames,
                JarNextName
            ],
            |l, _, _, _| filesystem::zip_file::link_jar(l)
        ),
        service!(
            [
                DatagramControl,
                DatagramEndpoint,
                DatagramLocal,
                DatagramOpen,
                DatagramTransfer
            ],
            |l, r, _, _| {
                crate::runtime_cli::datagrams::archive::link(l, move |value| r(value).nio_sockets())
            }
        ),
        service!([NioSelectorReady, NioSocketAddress, NioSocketControl, NioSocketEndpoint, NioSocketInherited, NioSocketOpenFamily, NioSocketOpenForOptions, NioSocketOption, NioSocketPeer, NioSocketTransfer] command [NioSocketInherited], |l, r, _, _| {
            crate::runtime_cli::datagrams::tcp::archive::link(l, move |value| {
                r(value).nio_sockets()
            })
        }),
        service!([ParseFloating], |l, _, _, _| floating_parse::link(l)),
        service!(
            [
                DurationArithmetic,
                DurationFormat,
                DurationParse,
                DurationParseDetailed,
                DurationScale,
                InstantEpochMilli,
                InstantFormat,
                InstantMath,
                InstantNow,
                InstantParse,
                InstantUntil,
                PeriodParse
            ],
            |l, _, _, _| instant::link(l)
        ),
        service!(
            [
                LocalZoneOffset,
                ZonedBuilderAppend,
                ZonedBuilderCase,
                ZonedBuilderCompose,
                ZonedBuilderCustomFraction,
                ZonedBuilderDirective,
                ZonedBuilderEdit,
                ZonedBuilderFinish,
                ZonedBuilderInstant,
                ZonedBuilderLookup,
                ZonedBuilderNew,
                ZonedBuilderNumber,
                ZonedBuilderOffset,
                ZonedBuilderOptional,
                ZonedCustomValue,
                ZonedDescription,
                ZonedField,
                ZonedFormat,
                ZonedLocalOffsets,
                ZonedLocalized,
                ZonedLocalizedPattern,
                ZonedLookupNew,
                ZonedLookupPut,
                ZonedOffsetAt,
                ZonedParse,
                ZonedParsePosition,
                ZonedParsedFields,
                ZonedParsedInfo,
                ZonedPatternCompile,
                ZonedPatternDecimal,
                ZonedPatternFormatFrom,
                ZonedPatternLayout,
                ZonedPatternLocale,
                ZonedPatternParse,
                ZonedPatternPreset,
                ZonedRemainingFields,
                ZonedResolveChanges,
                ZonedResolverFields,
                ZonedResumeParse,
                ZonedRulesFixed,
                ZonedSeasonOffsets,
                ZonedSkeleton,
                ZonedStartFieldsFrom,
                ZonedStepFields,
                ZonedTemporalAttach,
                ZonedTemporalFieldValue,
                ZonedTemporalParse,
                ZonedTemporalParts,
                ZonedTransition,
                ZonedZone
            ],
            |l, r, _, _| zoned_date_time::link(l, r)
        ),
        service!(
            [
                FormatIntegerRadix,
                PackageVersionCompatible,
                ParseSignedInteger,
                ParseUnsignedInteger
            ],
            |l, _, _, _| integer_parse::link(l)
        ),
        service!(
            [
                FutureAttach,
                FutureCancelSource,
                FutureDrive,
                FutureEvents,
                FutureHttpExecutor,
                FutureNotify,
                FutureResume,
                FutureSchedule,
                FutureWatch
            ],
            |l, r, _, _| stages::link(l, r)
        ),
        service!([Base64Encode], |l, _, _, _| base64::link_encode(l)),
        service!([Base64Decode], |l, _, _, _| base64::link_decode(l)),
        service!([Base64Separator], |l, _, _, _| base64::link_separator(l)),
        service!([Base64StreamRead, Base64StreamWrite], |l, _, _, _| {
            base64::link_streams(l)
        }),
        service!([KerberosDerive, KerberosTab, KerberosText], |l, r, _, _| {
            kerberos::link(l, r)
        }),
        service!([CatalogOpen, CatalogQuery], |l, _, _, _| catalog::link(l)),
        service!([SaslExchange], |l, _, _, _| sasl::link(l)),
        service!([FontRegisterHint], |l, r, _, _| unjw_awt::link_hints(
            l,
            move |s| &mut r(s).hint_keys
        )),
        service!([AwtLayoutBounds, AwtLayoutSize], |l, _, _, _| {
            unjw_awt::link_layout(l)
        }),
        service!([ColorFromHsb, ColorToHsb], |l, _, _, _| unjw_awt::link_hsb(
            l
        )),
        service!([NumericDescription, NumericShape], |l, _, _, _| {
            unjw_awt::link_numeric(l)
        }),
        service!(
            [
                Affine,
                AffineInfo,
                ArcGeometry,
                ArcSegment,
                CurveBounds,
                CurveRegion,
                CurveRoots,
                GraphicsBounds,
                GraphicsTransform
            ],
            |l, _, _, _| unjw_awt::link_affine(l)
        ),
        service!(
            [
                AreaOperation,
                PathCursor,
                PathEdit,
                PathInfo,
                PathQuery,
                PathStroke
            ],
            |l, _, _, _| unjw_awt::link_path2d(l)
        ),
        service!([GradientRaster], |l, _, _, _| unjw_awt::link_gradient(l)),
        service!(
            [GraphicsImage, GraphicsImageRegion, GraphicsImageSpan],
            |l, _, _, _| unjw_awt::link_blit(l)
        ),
        service!(
            [
                GraphicsAddSegment,
                GraphicsBeginPath,
                GraphicsClip,
                GraphicsClipBounds,
                GraphicsClipPath,
                GraphicsClipSpan,
                GraphicsContains,
                GraphicsFinishPath,
                GraphicsPathIterator,
                GraphicsPreciseBounds,
                GraphicsReadSegment,
                GraphicsRectanglePath
            ],
            |l, _, _, _| unjw_awt::link_clip(l)
        ),
        service!(
            [
                FontBoundsTracked,
                FontCodesTracked,
                FontCollection,
                FontCoverage,
                FontCoverageCmap,
                FontDecode,
                FontDescribe,
                FontFaceAt,
                FontGlyph,
                FontGlyphCmap,
                FontItalicAngle,
                FontLineMetrics,
                FontLoad,
                FontName,
                FontOpen,
                FontShapeTracked,
                FontStrike,
                GlyphEdit,
                GlyphEquals,
                GlyphGeometry,
                GlyphInfo,
                GlyphLogical,
                GlyphMatrix,
                GlyphPixels,
                GlyphPosition,
                GlyphSetMatrix,
                GlyphStrikeMetrics,
                GlyphVisual,
                GraphicsCurve,
                GraphicsGlyphs,
                GraphicsPath,
                GraphicsPolygon,
                GraphicsShape,
                GraphicsSpan,
                TextBackground,
                TextCaret,
                TextDecoration,
                TextGeometry,
                TextHasPath,
                TextHighlight,
                TextHitTest,
                TextJustify,
                TextLayout,
                TextLayoutTracked,
                TextLevel,
                TextLine,
                TextMapPoint,
                TextMeasure,
                TextPixels,
                TextRun,
                TextStyleRun,
                TextStyled,
                TextVisualRanges
            ],
            |l, _, _, _| unjw_awt::link_fonts(l)
        ),
        service!(
            [
                BigDecimalBinary,
                BigDecimalCompare,
                BigDecimalContext,
                BigDecimalDivide,
                BigDecimalExactDouble,
                BigDecimalParse,
                BigDecimalRead,
                BigDecimalRender,
                BigDecimalUnary,
                MathContextParse
            ],
            |l, _, _, _| big_decimal::link(l)
        ),
        service!(
            [
                BigIntegerBinary,
                BigIntegerCompare,
                BigIntegerFromBytes,
                BigIntegerFromLong,
                BigIntegerModPow,
                BigIntegerPair,
                BigIntegerParse,
                BigIntegerPrime,
                BigIntegerRandom,
                BigIntegerRead,
                BigIntegerRender,
                BigIntegerToBytes,
                BigIntegerUnary
            ],
            |l, _, _, _| big_integer::link(l)
        ),
        service!(
            [
                DigestClone,
                DigestFinish,
                DigestInit,
                DigestOpen,
                DigestReset,
                DigestUpdate
            ],
            |l, _, _, _| crypto::link_digest(l)
        ),
        service!(
            [
                CryptoRandomBytes,
                SecureRandomBytes,
                SecureRandomSeed,
                SecureRandomSha1
            ],
            |l, _, _, _| crypto::link_random(l)
        ),
        service!(
            [
                RestArgument,
                RestEventControl,
                RestEventOpen,
                RestEventWrite,
                RestHeader,
                RestMatch,
                RestPreconditions,
                RestRebind,
                RestReceive,
                RestRegister,
                RestRegisterMedia,
                RestReply,
                RestRequest,
                RestSelectVariant,
                RestTlsPoll,
                RestTlsSubmit
            ],
            |l, _, _, _| crypto::socket::link_rest(l)
        ),
        service!(
            [
                SocketAccept,
                SocketAddressInfo,
                SocketAlpn,
                SocketAlpnTask,
                SocketBindAddress,
                SocketCiphers,
                SocketConnect,
                SocketConnectAddress,
                SocketControl,
                SocketDefaultTlsName,
                SocketGenericOption,
                SocketHandshakeAlpn,
                SocketHandshakeSession,
                SocketKeyTask,
                SocketLayer,
                SocketOpen,
                SocketOpenDatagram,
                SocketOptions,
                SocketPeerAddress,
                SocketPeerKey,
                SocketRead,
                SocketSessionCertificates,
                SocketSetProxy,
                SocketSniTask,
                SocketTlsParameters,
                SocketTrustTask,
                SocketWrite
            ],
            |l, r, _, _| crypto::socket::link(l, r)
        ),
        service!(
            [
                TlsCipherSuites,
                TlsEngine,
                TlsEngineAlpn,
                TlsEngineAlpnTask,
                TlsEngineControl,
                TlsEngineDefaultName,
                TlsEngineHandshakeSession,
                TlsEngineKeyTask,
                TlsEngineOptions,
                TlsEngineParameters,
                TlsEnginePeerKey,
                TlsEngineSessionCertificates,
                TlsEngineSniTask,
                TlsEngineTransfer,
                TlsEngineTrustTask,
                TlsEngineWithPeer
            ],
            |l, _, _, _| crypto::link_engine(l)
        ),
        service!(
            [
                AgreementAccepts,
                AgreementDerive,
                AlpnDecision,
                AsymmetricAvailable,
                AsymmetricDecode,
                AsymmetricGenerate,
                AsymmetricOpen,
                AsymmetricParams,
                CertificateAlgorithm,
                CertificateAltName,
                CertificateAltNames,
                CertificateAnchorConstraints,
                CertificateBasicConstraints,
                CertificateBinary,
                CertificateBlockDecode,
                CertificateBlockFeed,
                CertificateBlockPkcs7,
                CertificateBlockPkcs7Crls,
                CertificateBlockStart,
                CertificateCanVerify,
                CertificateCompare,
                CertificateDate,
                CertificateDescription,
                CertificateEncode,
                CertificateExtensionOids,
                CertificateExtensionValue,
                CertificateHash,
                CertificateHexDump,
                CertificateIdentifierMatch,
                CertificateInvalidityDate,
                CertificateKeyUsage,
                CertificateParameters,
                CertificatePathCheckCrls,
                CertificatePathDecode,
                CertificatePathEncode,
                CertificatePathNext,
                CertificatePathSearch,
                CertificatePathValidateAnchors,
                CertificatePolicyExpected,
                CertificatePolicyNode,
                CertificatePolicyQualifier,
                CertificatePolicyText,
                CertificatePolicyTreeOptions,
                CertificatePrincipal,
                CertificatePssSpec,
                CertificatePublicKey,
                CertificateRead,
                CertificateSerial,
                CertificateUniqueId,
                CertificateVerify,
                CertificateVersion,
                CipherInit,
                CipherIv,
                CipherOpen,
                CipherParametersDer,
                CipherParametersName,
                CipherParametersText,
                CipherSize,
                CipherTransfer,
                CrlAlgorithm,
                CrlBinary,
                CrlDate,
                CrlEncode,
                CrlEntryAt,
                CrlExtension,
                CrlInteger,
                CrlIssuer,
                CrlNumber,
                CrlRevoked,
                CrlSerial,
                DesMaterial,
                DhComponent,
                DhConfigure,
                DhGenerate,
                DhImport,
                DhLength,
                DhParameterDer,
                DhParameterText,
                DhParameters,
                DsaConfigure,
                DsaGenerate,
                DsaParameterDer,
                DsaParameterText,
                DsaParameters,
                GssOid,
                KeyCertificateChain,
                KeyManagerAliases,
                KeyManagerOpen,
                KeyManagerPrivateKey,
                KeyStoreAliases,
                KeyStoreCertificate,
                KeyStoreCreationDate,
                KeyStoreDomainFinish,
                KeyStoreDomainMember,
                KeyStoreDomainOpen,
                KeyStoreDomainPlan,
                KeyStoreEntryType,
                KeyStoreLoad,
                KeyStoreOpen,
                KeyStoreOpenCompatible,
                KeyStorePrivateKey,
                KeyStoreProbe,
                KeyStoreReadAttributes,
                KeyStoreSetCertificate,
                KeyStoreSetPrivateKey,
                KeyStoreSetProtectedKey,
                KeyStoreSize,
                KeyStoreStore,
                KeyStoreUnqualifyAlias,
                PbePassword,
                PbeRecover,
                PbkdfDerive,
                PbkdfOpen,
                Pkcs12AttributeDecode,
                Pkcs12AttributeEncode,
                PrivateKeyAlgorithm,
                PrivateKeyEncode,
                PublicKeyAlgorithm,
                PublicKeyEncode,
                SecretKeyName,
                SecurityKeyBytes,
                SecurityKeyComponent,
                SecurityKeyKind,
                SelectorAddName,
                SelectorConstraints,
                SelectorExtension,
                SelectorKeyAlgorithm,
                SelectorMatchNames,
                SelectorNameCount,
                SelectorNamesText,
                SelectorOidValid,
                SelectorPathNames,
                SelectorPublicKey,
                SignatureFinish,
                SignatureInit,
                SignatureLegacyJsse,
                SignatureNeedsDigest,
                SignatureOpen,
                SignatureParams,
                SignatureProvider,
                SignatureUpdate,
                SniDecision,
                SniHostName,
                SniNameValue,
                SniRegexCompileVersioned,
                SniRegexMatches,
                TlsBindingNames,
                TlsBindingValue,
                TlsCacheControl,
                TlsCacheIds,
                TlsCacheLookup,
                TlsContextFor,
                TlsExportKeyingMaterial,
                TlsInit,
                TlsInitJavaKeys,
                TlsInitBuiltinPeerTrust,
                TlsInitJavaPeerTrust,
                TlsInitManagers,
                TlsKeyCertificate,
                TlsKeyDecision,
                TlsOpen,
                TlsOpenConfigured,
                TlsOpenWithCipherOrder,
                TlsOpenWithPeerTrust,
                TlsProtocols,
                TlsSessionChain,
                TlsSessionContext,
                TlsSessionEqual,
                TlsSessionHash,
                TlsSessionId,
                TlsSessionPrincipal,
                TlsSessionServerNames,
                TlsSessionState,
                TlsSessionStatuses,
                TlsSessionView,
                TlsSignatureSchemes,
                TlsTrustCheck,
                TlsTrustDecision,
                TlsTrustEndpoint,
                TlsTrustIssuers,
                TlsTrustManager,
                TlsTrustPath,
                TlsTrustPurpose,
                TlsTrustSetIssuers,
                TlsUpdateHandshakeView,
                TrustAlgorithm,
                X500Aliases,
                X500Encode,
                X500Equal,
                X500Hash,
                X500Name,
                X500NameMapped,
                X500Parse,
                X500ParseMapped,
                X500Read
            ],
            |l, r, _, _| crypto::link(l, r)
        ),
        service!([CaptureStackTrace], |l, r, _, _| stack_trace::link(l, r)),
        service!(
            [
                CheckModulePackageAccess,
                CheckProxyModulePackage,
                ClassLoadingMetric,
                ConfigureProxyModule,
                GetNestHost,
                GetNestMembers,
                ImposeLoadingConstraint,
                ModuleCanUse,
                ModuleUsesClass,
                CheckProxyInterfacesAccess,
                ReadArchiveClassId,
                ReadArchiveDefinition,
                ReadModuleNativeAccess,
                ReadProxyModule,
                ReadProxyModuleDescriptor,
                RecordLoaderInitiation,
                RegisterArchiveClass,
                RegisterNest,
                TransferArchiveStaticReference,
                UpdateModule
            ],
            |l, r, _, _| dynamic_classes::link_shared(l, r)
        ),
        service!([DefinedVirtualReceiver], |l, r, _, _| {
            dynamic_classes::link_virtual_receiver(l, r)
        }),
        service!([DefinedClassSimpleName], |l, r, _, _| {
            dynamic_classes::link_simple_name(l, r)
        }),
    ]
}

// The order of a work list never becomes the link order. Mark the slots,
// then use the same ordered selection for verification and execution.
#[cfg(feature = "compiler")]
fn registry() -> impl Iterator<Item = &'static Service<crate::runtime_cli::core_host::Host>> {
    groups().into_iter().flatten()
}

#[cfg(all(test, feature = "compiler"))]
pub(in crate::runtime_cli) fn group_imports()
-> impl Iterator<Item = &'static [unjw_host_abi::Import]> {
    registry().map(|entry| entry.contract.provides)
}

#[cfg(feature = "compiler")]
pub(in crate::runtime_cli) fn plan_services(
    imports: &std::collections::HashSet<(&str, &str)>,
    slots: &mut [u8],
) -> bool {
    // Reuse the CLI store specialization. Instantiating services for a
    // separate metadata-only store would duplicate all the host callbacks.
    let entries: Vec<_> = registry().map(|g| &g.contract).collect();
    registry::resolve(&entries, imports, slots)
}

#[cfg(all(test, feature = "compiler"))]
mod host_abi_tests {
    use super::*;
    use std::collections::HashSet;
    use unjw_host_abi::{Import, MODULE};

    #[test]
    fn advertised_imports_match_each_registration() -> anyhow::Result<()> {
        use crate::runtime_cli::{core_host, engine};
        use std::{collections::BTreeSet, path::Path};
        let engine = engine(false)?;
        let host = core_host::host(
            Path::new(""),
            &[],
            &[],
            &[],
            &Default::default(),
            &wasm_encoder::Module::new().finish(),
            None,
        )?;
        let mut store = wasmtime::Store::new(&engine, host);
        let mut seen = BTreeSet::new();
        for group in registry() {
            let mut linker = wasmtime::Linker::new(&engine);
            (group.register)(
                &mut linker,
                core_host::runtime,
                Some(core_host::wasi),
                |_| None,
            )?;
            let mut expected = BTreeSet::new();
            for &id in group.contract.provides {
                for name in id.names() {
                    assert!(seen.insert(name), "duplicate provider for {name}");
                    expected.insert((MODULE, name));
                }
            }
            let actual = linker
                .iter(&mut store)
                .map(|(m, n, _)| (m, n))
                .collect::<BTreeSet<_>>();
            assert_eq!(actual, expected);
            assert!(
                group
                    .contract
                    .command
                    .iter()
                    .all(|id| group.contract.provides.contains(id))
            );
            for id in group.contract.requires {
                assert!(
                    registry().any(|g| g.contract.provides.contains(id)),
                    "missing {}",
                    id.name()
                );
            }
        }
        Ok(())
    }

    #[test]
    fn every_import_and_alias_selects_its_provider() {
        let mut slots = [0; SERVICE_COUNT];
        for (i, g) in registry().enumerate() {
            for &id in g.contract.provides {
                for name in id.names() {
                    let command = plan_services(&HashSet::from([(MODULE, name)]), &mut slots);
                    assert_eq!(command, g.contract.command.contains(&id), "{name}");
                    assert_eq!(slots[i], 1, "{name}");
                    if g.contract.requires.is_empty() {
                        assert_eq!(slots.iter().filter(|s| **s != 0).count(), 1, "{name}");
                    }
                }
            }
        }
    }

    #[test]
    fn lightweight_imports_do_not_pull_in_unrelated_services() {
        use Import::*;
        for (needed, excluded) in [
            (InetAddressCreate, HttpClientTasks),
            (PollHttp, SendHttpWithClient),
            (PollWebSocketWithClient, StartWebSocketWithCookies),
            (HttpHeadersText, HttpClientTasks),
            (LoggingConfiguration, ElConfiguration),
            (LoggingConfiguration, RestConfiguration),
            (HttpClientTasks, RestEvents),
            (HttpClientTasks, RestCookieParse),
            (HttpClientTasks, RestMultipart),
            (HttpClientTasks, RestCacheParse),
            (UriCheckVersioned, RestUriTransform),
            (SocketOpen, RestRequest),
            (SocketOpen, TlsEngine),
            (ClassFileParseOptions, ClassFileFrameLocals),
            (ClassFileParseOptions, RunJavaCompiler),
            (DomAdopt, XmlDsigRun),
            (XmlParseInput, XmlDsigKeyInfo),
            (XmlDsigRun, DomAdopt),
            (SymbolicDescriptor, ClassFileParseOptions),
            (ParseDeclaration, ClassFileStoreLocal),
            (JavaCompilerOption, RunJavaCompiler),
            (NewJavaCompilerModuleTable, RunJavadoc),
            (JavaCompilerFileAt, AnalyzeJavaTask),
            (DigestOpen, TlsOpen),
            (DigestOpen, SocketOpen),
            (SecureRandomBytes, DigestOpen),
            (ComparePrimitiveArrays, ParallelSortPrimitiveArray),
            (RegisterArrayClass, RegisterReflectionMetadata),
            (ReadLocalProxyIndex, RegisterHandleProxy),
            (ModuleDescriptorNames, ReadModuleDescriptor),
            (StreamWriterEncode, CharsetAliases),
            (ResourceIndex, FileAttribute),
            (ResourceBytes, ZipFileOpen),
            (ResourceCopy, JarFileSignerChains),
            (FileAttribute, ZipFileOpen),
            (ZipOutputOpen, DirectoryOpen),
            (ZipFileOpen, JarFileSignerChains),
            (ZipFileRead, ZipFsCommit),
        ] {
            let mut slots = [0; SERVICE_COUNT];
            plan_services(&HashSet::from([(MODULE, needed.name())]), &mut slots);
            assert!(registry().zip(slots).all(|(service, bit)| {
                bit == 0 || !service.contract.provides.contains(&excluded)
            }), "{} unexpectedly selects {}", needed.name(), excluded.name());
        }
    }

    #[test]
    fn selected_groups_match_imports_and_aliases() {
        for id in [
            Import::ImageIccColor,
            Import::ImageIccCmyk,
            Import::ImageReaderOpen,
            Import::ImageIccData,
            Import::Base64Encode,
            Import::MidiHeader,
            Import::SampledInspect,
        ] {
            for name in id.names() {
                let mut slots = [0; SERVICE_COUNT];
                let command = plan_services(&HashSet::from([(MODULE, name)]), &mut slots);
                assert!(!command);
                let selected: Vec<_> = registry()
                    .zip(slots)
                    .filter_map(|(g, s)| (s != 0).then_some(g))
                    .collect();
                assert_eq!(selected.len(), 1, "{name}");
                assert!(selected[0].contract.provides.contains(&id));
                assert!(!selected[0].contract.provides.contains(&Import::ImageDecode));
                if id != Import::ImageReaderOpen {
                    assert_eq!(selected[0].contract.provides.len(), 1, "{name}");
                }
            }
        }
    }
}

/// Test-only link controls consume the same ordered groups as the launcher.
/// Include names so a changed group count cannot silently shift the control.
#[cfg(feature = "compiler")]
pub(in crate::runtime_cli) fn group_layout() -> String {
    let mut output = String::new();
    for (family, entries) in [
        "shared",
        "management",
        "image",
        "regex",
        "structured",
        "base",
    ]
    .into_iter()
    .zip(groups::<crate::runtime_cli::core_host::Host>())
    {
        for group in entries {
            output.push_str(family);
            output.push(' ');
            output.push_str(group.symbol);
            for id in group.contract.provides {
                output.push(' ');
                output.push_str(id.name());
            }
            output.push('\n');
        }
    }
    output
}
