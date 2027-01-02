//! Java concurrency types used by the archive runtime.

mod adder;
pub(super) mod array_blocking_queue;
mod async_task;
mod atomic_array;
mod atomic_boolean;
mod atomic_integer;
mod atomic_pair;
mod atomic_reference;
mod atomic_reference_array;
pub(super) mod blocking_queue;
pub(super) mod count_down_latch;
mod cyclic_barrier;
mod deadlines;
mod delay_queue;
pub(super) mod executor;
mod executor_bulk;
pub(super) mod field_updater;
pub(super) mod future_state;
mod future_task;
mod future_display;
pub(in crate::wasm::bytecode) mod linked_blocking_deque;
pub(super) mod locks;
mod phaser;
pub(super) mod priority_blocking_queue;
mod queue_bulk;
mod stage_defaults;
pub(super) mod stages;
pub(super) mod structured;
pub(super) mod synchronous_queue;
mod thread_factory;
pub(super) mod thread_pool;
mod thread_random;
pub(super) mod time_unit;
mod timer;
mod services;
mod publisher;
mod stamped;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, PRIVATE, PUBLIC, STATIC},
    wasm::archive_runtime::{self as abi, Import, future::*},
};

use super::{
    Body, Signature, Value, crypto, enums,
    exceptions::{self, Builtin, CAUSE_FIELD, PAYLOAD, TAG},
    http,
    link::{Linker, NULL_REF},
    threads::lock_support,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Future,
    FutureState,
    Scope,
    ShutdownOnFailure,
    ShutdownOnSuccess,
    LegacySubtask,
    ScopeImpl,
    ScopeConfig,
    ScopeConfigImpl,
    ScopeTimer,
    Subtask,
    SubtaskImpl,
    SubtaskState,
    Joiner,
    JoinerImpl,
    Stage,
    Completable,
    MinimalStage,
    HttpFuture,
    HandledHttpFuture,
    MinimalHttpFuture,
    Listener,
    StagePair,
    TimeUnit,
    AtomicBoolean,
    AtomicInteger,
    AtomicIntegerFieldUpdater,
    IntegerFieldUpdaterImpl,
    AtomicLongFieldUpdater,
    LongFieldUpdaterImpl,
    AtomicReferenceFieldUpdater,
    ReferenceFieldUpdaterImpl,
    AtomicLong,
    AtomicLongArray,
    AtomicIntegerArray,
    AtomicMarkableReference,
    AtomicStampedReference,
    AtomicReference,
    AtomicReferenceArray,
    Striped64,
    LongAdder,
    DoubleAdder,
    LongAdderProxy,
    DoubleAdderProxy,
    LongAccumulator,
    DoubleAccumulator,
    LongAccumulatorProxy,
    DoubleAccumulatorProxy,
    Lock,
    LockSupport,
    ReentrantLock,
    MapSegment,
    LockSync,
    LockNonfairSync,
    LockFairSync,
    ReadWriteSync,
    ReadWriteFairSync,
    ReadWriteNonfairSync,
    ReadWriteLock,
    ReentrantReadWriteLock,
    ReadLock,
    WriteLock,
    OwnableSynchronizer,
    QueuedSynchronizer,
    LongSynchronizer,
    Semaphore,
    SemaphoreSync,
    SemaphoreFair,
    SemaphoreNonfair,
    Condition,
    LockCondition,
    LongCondition,
    LockQueue,
    LockWaiter,
    Executors,
    RunnableAdapter,
    LoaderRunnable,
    ActionAdapter,
    CheckedActionAdapter,
    PrivilegedCallable,
    LoaderCallable,
    DefaultThreadFactory,
    ExecutorService,
    AbstractExecutorService,
    RunnableFuture,
    FutureTask,
    CountDownLatch,
    CyclicBarrier,
    Phaser,
    BarrierGeneration,
    Exchanger,
    Observable,
    Observer,
    CompletionService,
    ExecutorCompletionService,
    TransferQueue,
    LinkedTransferQueue,
    StampedLock,
    StampedRead,
    StampedWrite,
    StampedBoth,
    Timer,
    TimerTask,
    TimerWorker,
    TimerEntry,
    TimerReaper,
    AsyncSupply,
    AsyncRun,
    AsyncStage,
    DelayedExecutor,
    SubmissionPublisher,
    PublisherSubscription,
    PublisherConsumer,
    AsyncMarker,
    QueueingFuture,
    BlockingQueue,
    LinkedBlockingQueue,
    BlockingDeque,
    LinkedBlockingDeque,
    LinkedDequeNode,
    LinkedDequeIterator,
    LinkedDequeDescendingIterator,
    ConcurrentLinkedDeque,
    ThreadLocalRandom,
    ConcurrentDequeNode,
    ConcurrentDequeIterator,
    ConcurrentDequeDescendingIterator,
    ConcurrentDequeSpliterator,
    ArrayBlockingQueue,
    ArrayQueueEntry,
    ArrayQueueIterator,
    SynchronousQueue,
    SynchronousWaiter,
    SyncWaitQueue,
    SyncFifoWaitQueue,
    SyncLifoWaitQueue,
    TransferIterator,
    Delayed,
    DelayQueue,
    PriorityBlockingQueue,
    PriorityBlockingIterator,
    PriorityBlockingSpliterator,
    RecoveryHandler,
    Pool(thread_pool::Kind),
}

use Class::*;

impl Class {
    pub const ALL: &'static [Self] = &[
        Future,
        FutureState,
        Scope,
        ShutdownOnFailure,
        ShutdownOnSuccess,
        LegacySubtask,
        ScopeImpl,
        ScopeConfig,
        ScopeConfigImpl,
        ScopeTimer,
        Subtask,
        SubtaskImpl,
        SubtaskState,
        Joiner,
        JoinerImpl,
        Stage,
        Completable,
        MinimalStage,
        HttpFuture,
        HandledHttpFuture,
        MinimalHttpFuture,
        Listener,
        StagePair,
        TimeUnit,
        AtomicBoolean,
        AtomicInteger,
        AtomicIntegerFieldUpdater,
        IntegerFieldUpdaterImpl,
        AtomicLongFieldUpdater,
        LongFieldUpdaterImpl,
        AtomicReferenceFieldUpdater,
        ReferenceFieldUpdaterImpl,
        AtomicLong,
        AtomicLongArray,
        AtomicIntegerArray,
        AtomicMarkableReference,
        AtomicStampedReference,
        AtomicReference,
        AtomicReferenceArray,
        Striped64,
        LongAdder,
        DoubleAdder,
        LongAdderProxy,
        DoubleAdderProxy,
        LongAccumulator,
        DoubleAccumulator,
        LongAccumulatorProxy,
        DoubleAccumulatorProxy,
        Lock,
        LockSupport,
        ReentrantLock,
        MapSegment,
        LockSync,
        LockNonfairSync,
        LockFairSync,
        ReadWriteSync,
        ReadWriteFairSync,
        ReadWriteNonfairSync,
        ReadWriteLock,
        ReentrantReadWriteLock,
        ReadLock,
        WriteLock,
        OwnableSynchronizer,
        QueuedSynchronizer,
        LongSynchronizer,
        Semaphore,
        SemaphoreSync,
        SemaphoreFair,
        SemaphoreNonfair,
        Condition,
        LockCondition,
        LongCondition,
        LockQueue,
        LockWaiter,
        Executors,
        RunnableAdapter,
        LoaderRunnable,
        ActionAdapter,
        CheckedActionAdapter,
        PrivilegedCallable,
        LoaderCallable,
        DefaultThreadFactory,
        ExecutorService,
        AbstractExecutorService,
        RunnableFuture,
        FutureTask,
        CountDownLatch,
        CyclicBarrier,
        Phaser,
        BarrierGeneration,
        Exchanger,
        Observable,
        Observer,
        CompletionService,
        ExecutorCompletionService,
        TransferQueue,
        LinkedTransferQueue,
        StampedLock,
        StampedRead,
        StampedWrite,
        StampedBoth,
        Timer,
        TimerTask,
        TimerWorker,
        TimerEntry,
        TimerReaper,
        AsyncSupply,
        AsyncRun,
        AsyncStage,
        DelayedExecutor,
        SubmissionPublisher,
        PublisherSubscription,
        PublisherConsumer,
        AsyncMarker,
        QueueingFuture,
        BlockingQueue,
        LinkedBlockingQueue,
        BlockingDeque,
        LinkedBlockingDeque,
        LinkedDequeNode,
        LinkedDequeIterator,
        LinkedDequeDescendingIterator,
        ConcurrentLinkedDeque,
        ThreadLocalRandom,
        ConcurrentDequeNode,
        ConcurrentDequeIterator,
        ConcurrentDequeDescendingIterator,
        ConcurrentDequeSpliterator,
        ArrayBlockingQueue,
        ArrayQueueEntry,
        ArrayQueueIterator,
        SynchronousQueue,
        SynchronousWaiter,
        TransferIterator,
        Delayed,
        DelayQueue,
        PriorityBlockingQueue,
        PriorityBlockingIterator,
        PriorityBlockingSpliterator,
        Pool(thread_pool::Kind::ForkPool),
        Pool(thread_pool::Kind::ForkFactory),
        Pool(thread_pool::Kind::ManagedBlocker),
        Pool(thread_pool::Kind::DefaultForkFactory),
        Pool(thread_pool::Kind::ForkThread),
        Pool(thread_pool::Kind::ForkAdapter),
        Pool(thread_pool::Kind::ForkTask),
        Pool(thread_pool::Kind::SubmittedTask),
        Pool(thread_pool::Kind::RecursiveTask),
        Pool(thread_pool::Kind::RecursiveAction),
        Pool(thread_pool::Kind::CountedCompleter),
        Pool(thread_pool::Kind::TaskComputation),
        Pool(thread_pool::Kind::ForkSubmission),
        Pool(thread_pool::Kind::ForkTimeout),
        Pool(thread_pool::Kind::AdaptedCallable),
        Pool(thread_pool::Kind::Pool),
        Pool(thread_pool::Kind::Worker),
        Pool(thread_pool::Kind::PerTaskPool),
        Pool(thread_pool::Kind::PerTaskRunner),
        Pool(thread_pool::Kind::Handler),
        Pool(thread_pool::Kind::Abort),
        Pool(thread_pool::Kind::CallerRuns),
        Pool(thread_pool::Kind::Discard),
        Pool(thread_pool::Kind::DiscardOldest),
        Pool(thread_pool::Kind::Delegated),
        Pool(thread_pool::Kind::DelegatedScheduled),
        Pool(thread_pool::Kind::FinalizableSingle),
        Pool(thread_pool::Kind::AutoShutdownSingle),
        Pool(thread_pool::Kind::AutoShutdownAction),
        Pool(thread_pool::Kind::ScheduledService),
        Pool(thread_pool::Kind::ScheduledFuture),
        Pool(thread_pool::Kind::RunnableScheduled),
        Pool(thread_pool::Kind::ScheduledPool),
        Pool(thread_pool::Kind::ScheduledTask),
        Pool(thread_pool::Kind::DelayedWorkQueue),
        RecoveryHandler,
        SyncWaitQueue,
        SyncFifoWaitQueue,
        SyncLifoWaitQueue,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scope => "java/util/concurrent/StructuredTaskScope",
            ShutdownOnFailure => "java/util/concurrent/StructuredTaskScope$ShutdownOnFailure",
            ShutdownOnSuccess => "java/util/concurrent/StructuredTaskScope$ShutdownOnSuccess",
            LegacySubtask => "java/util/concurrent/StructuredTaskScope$SubtaskImpl",
            ScopeImpl => "java/util/concurrent/StructuredTaskScopeImpl",
            ScopeConfig => "java/util/concurrent/StructuredTaskScope$Configuration",
            ScopeConfigImpl => "java/util/concurrent/StructuredTaskScopeImpl$ConfigImpl",
            ScopeTimer => "unjw/internal/ScopeTimer",
            Subtask => "java/util/concurrent/StructuredTaskScope$Subtask",
            SubtaskImpl => "java/util/concurrent/StructuredTaskScopeImpl$SubtaskImpl",
            SubtaskState => "java/util/concurrent/StructuredTaskScope$Subtask$State",
            Joiner => "java/util/concurrent/StructuredTaskScope$Joiner",
            JoinerImpl => "java/util/concurrent/StructuredTaskScopeImpl$JoinerImpl",
            Future => "java/util/concurrent/Future",
            FutureState => "java/util/concurrent/Future$State",
            Stage => "java/util/concurrent/CompletionStage",
            Completable => "java/util/concurrent/CompletableFuture",
            MinimalStage => "java/util/concurrent/CompletableFuture$MinimalStage",
            MinimalHttpFuture => "jdk/internal/net/http/common/MinimalFuture",
            HttpFuture => "unjw/internal/ArchiveHttpFuture",
            HandledHttpFuture => "unjw/internal/HandledHttpFuture",
            RecoveryHandler => "unjw/internal/StageRecoveryHandler",
            Listener => "unjw/internal/FutureListener",
            StagePair => "unjw/internal/StagePair",
            TimeUnit => "java/util/concurrent/TimeUnit",
            AtomicBoolean => "java/util/concurrent/atomic/AtomicBoolean",
            AtomicInteger => "java/util/concurrent/atomic/AtomicInteger",
            AtomicIntegerFieldUpdater => "java/util/concurrent/atomic/AtomicIntegerFieldUpdater",
            IntegerFieldUpdaterImpl => {
                "java/util/concurrent/atomic/AtomicIntegerFieldUpdater$AtomicIntegerFieldUpdaterImpl"
            }
            AtomicReferenceFieldUpdater => {
                "java/util/concurrent/atomic/AtomicReferenceFieldUpdater"
            }
            ReferenceFieldUpdaterImpl => {
                "java/util/concurrent/atomic/AtomicReferenceFieldUpdater$AtomicReferenceFieldUpdaterImpl"
            }
            AtomicLongFieldUpdater => "java/util/concurrent/atomic/AtomicLongFieldUpdater",
            LongFieldUpdaterImpl => "java/util/concurrent/atomic/AtomicLongFieldUpdater$CASUpdater",
            AtomicLong => "java/util/concurrent/atomic/AtomicLong",
            AtomicLongArray => "java/util/concurrent/atomic/AtomicLongArray",
            AtomicIntegerArray => "java/util/concurrent/atomic/AtomicIntegerArray",
            AtomicMarkableReference => "java/util/concurrent/atomic/AtomicMarkableReference",
            AtomicStampedReference => "java/util/concurrent/atomic/AtomicStampedReference",
            AtomicReference => "java/util/concurrent/atomic/AtomicReference",
            AtomicReferenceArray => "java/util/concurrent/atomic/AtomicReferenceArray",
            Striped64 => "java/util/concurrent/atomic/Striped64",
            LongAdder => "java/util/concurrent/atomic/LongAdder",
            DoubleAdder => "java/util/concurrent/atomic/DoubleAdder",
            LongAdderProxy => "java/util/concurrent/atomic/LongAdder$SerializationProxy",
            DoubleAdderProxy => "java/util/concurrent/atomic/DoubleAdder$SerializationProxy",
            LongAccumulator => "java/util/concurrent/atomic/LongAccumulator",
            DoubleAccumulator => "java/util/concurrent/atomic/DoubleAccumulator",
            LongAccumulatorProxy => {
                "java/util/concurrent/atomic/LongAccumulator$SerializationProxy"
            }
            DoubleAccumulatorProxy => {
                "java/util/concurrent/atomic/DoubleAccumulator$SerializationProxy"
            }
            Lock => "java/util/concurrent/locks/Lock",
            LockSupport => "java/util/concurrent/locks/LockSupport",
            ReentrantLock => "java/util/concurrent/locks/ReentrantLock",
            MapSegment => "java/util/concurrent/ConcurrentHashMap$Segment",
            LockSync => "java/util/concurrent/locks/ReentrantLock$Sync",
            LockNonfairSync => "java/util/concurrent/locks/ReentrantLock$NonfairSync",
            LockFairSync => "java/util/concurrent/locks/ReentrantLock$FairSync",
            ReadWriteLock => "java/util/concurrent/locks/ReadWriteLock",
            ReentrantReadWriteLock => "java/util/concurrent/locks/ReentrantReadWriteLock",
            ReadWriteSync => "java/util/concurrent/locks/ReentrantReadWriteLock$Sync",
            ReadWriteFairSync => "java/util/concurrent/locks/ReentrantReadWriteLock$FairSync",
            ReadWriteNonfairSync => "java/util/concurrent/locks/ReentrantReadWriteLock$NonfairSync",
            ReadLock => "java/util/concurrent/locks/ReentrantReadWriteLock$ReadLock",
            WriteLock => "java/util/concurrent/locks/ReentrantReadWriteLock$WriteLock",
            OwnableSynchronizer => "java/util/concurrent/locks/AbstractOwnableSynchronizer",
            LongSynchronizer => "java/util/concurrent/locks/AbstractQueuedLongSynchronizer",
            QueuedSynchronizer => "java/util/concurrent/locks/AbstractQueuedSynchronizer",
            Semaphore => "java/util/concurrent/Semaphore",
            SemaphoreSync => "java/util/concurrent/Semaphore$Sync",
            SemaphoreFair => "java/util/concurrent/Semaphore$FairSync",
            SemaphoreNonfair => "java/util/concurrent/Semaphore$NonfairSync",
            Condition => "java/util/concurrent/locks/Condition",
            LongCondition => "java/util/concurrent/locks/AbstractQueuedLongSynchronizer$ConditionObject",
            LockCondition => {
                "java/util/concurrent/locks/AbstractQueuedSynchronizer$ConditionObject"
            }
            LockQueue => "unjw/internal/LockQueue",
            LockWaiter => "unjw/internal/LockWaiter",
            Executors => "java/util/concurrent/Executors",
            LoaderRunnable => "java/util/concurrent/Executors$PrivilegedThreadFactory$1",
            RunnableAdapter => "java/util/concurrent/Executors$RunnableAdapter",
            ActionAdapter => "java/util/concurrent/Executors$1",
            CheckedActionAdapter => "java/util/concurrent/Executors$2",
            PrivilegedCallable => "java/util/concurrent/Executors$PrivilegedCallable",
            LoaderCallable => "java/util/concurrent/Executors$PrivilegedCallableUsingCurrentClassLoader",
            DefaultThreadFactory => "java/util/concurrent/Executors$DefaultThreadFactory",
            ExecutorService => "java/util/concurrent/ExecutorService",
            AbstractExecutorService => "java/util/concurrent/AbstractExecutorService",
            RunnableFuture => "java/util/concurrent/RunnableFuture",
            FutureTask => "java/util/concurrent/FutureTask",
            Phaser => "java/util/concurrent/Phaser",
            CyclicBarrier => "java/util/concurrent/CyclicBarrier",
            BarrierGeneration => "java/util/concurrent/CyclicBarrier$Generation",
            CountDownLatch => "java/util/concurrent/CountDownLatch",
            Exchanger => "java/util/concurrent/Exchanger",
            Observable => "java/util/Observable",
            Observer => "java/util/Observer",
            CompletionService => "java/util/concurrent/CompletionService",
            ExecutorCompletionService => "java/util/concurrent/ExecutorCompletionService",
            LinkedTransferQueue => "java/util/concurrent/LinkedTransferQueue",
            TransferQueue => "java/util/concurrent/TransferQueue",
            StampedLock => "java/util/concurrent/locks/StampedLock",
            StampedRead => "java/util/concurrent/locks/StampedLock$ReadLockView",
            StampedWrite => "java/util/concurrent/locks/StampedLock$WriteLockView",
            StampedBoth => "java/util/concurrent/locks/StampedLock$ReadWriteLockView",
            Timer => "java/util/Timer",
            TimerTask => "java/util/TimerTask",
            TimerWorker => "unjw/internal/TimerWorker",
            TimerEntry => "unjw/internal/TimerEntry",
            TimerReaper => "unjw/internal/TimerReaper",
            AsyncSupply => "java/util/concurrent/CompletableFuture$AsyncSupply",
            AsyncRun => "java/util/concurrent/CompletableFuture$AsyncRun",
            DelayedExecutor => "java/util/concurrent/CompletableFuture$DelayedExecutor",
            AsyncStage => "unjw/internal/AsyncStage",
            SubmissionPublisher => "java/util/concurrent/SubmissionPublisher",
            PublisherSubscription => "unjw/internal/PublisherSubscription",
            PublisherConsumer => "unjw/internal/PublisherConsumer",
            AsyncMarker => "java/util/concurrent/CompletableFuture$AsynchronousCompletionTask",
            QueueingFuture => "java/util/concurrent/ExecutorCompletionService$QueueingFuture",
            BlockingQueue => "java/util/concurrent/BlockingQueue",
            LinkedBlockingQueue => "java/util/concurrent/LinkedBlockingQueue",
            BlockingDeque => "java/util/concurrent/BlockingDeque",
            LinkedBlockingDeque => "java/util/concurrent/LinkedBlockingDeque",
            LinkedDequeNode => "java/util/concurrent/LinkedBlockingDeque$Node",
            LinkedDequeIterator => "java/util/concurrent/LinkedBlockingDeque$Itr",
            LinkedDequeDescendingIterator => {
                "java/util/concurrent/LinkedBlockingDeque$DescendingItr"
            }
            ConcurrentLinkedDeque => "java/util/concurrent/ConcurrentLinkedDeque",
            ThreadLocalRandom => "java/util/concurrent/ThreadLocalRandom",
            ConcurrentDequeNode => "java/util/concurrent/ConcurrentLinkedDeque$Node",
            ConcurrentDequeIterator => "java/util/concurrent/ConcurrentLinkedDeque$Itr",
            ConcurrentDequeDescendingIterator => {
                "java/util/concurrent/ConcurrentLinkedDeque$DescendingItr"
            }
            ConcurrentDequeSpliterator => {
                "java/util/concurrent/ConcurrentLinkedDeque$CLDSpliterator"
            }
            ArrayBlockingQueue => "java/util/concurrent/ArrayBlockingQueue",
            ArrayQueueEntry => "unjw/internal/ArrayBlockingQueueEntry",
            ArrayQueueIterator => "java/util/concurrent/ArrayBlockingQueue$Itr",
            SynchronousQueue => "java/util/concurrent/SynchronousQueue",
            SynchronousWaiter => "unjw/internal/SynchronousQueueWaiter",
            SyncWaitQueue => "java/util/concurrent/SynchronousQueue$WaitQueue",
            SyncFifoWaitQueue => "java/util/concurrent/SynchronousQueue$FifoWaitQueue",
            SyncLifoWaitQueue => "java/util/concurrent/SynchronousQueue$LifoWaitQueue",
            TransferIterator => "unjw/internal/TransferQueueIterator",
            Delayed => "java/util/concurrent/Delayed",
            DelayQueue => "java/util/concurrent/DelayQueue",
            PriorityBlockingQueue => "java/util/concurrent/PriorityBlockingQueue",
            PriorityBlockingIterator => "java/util/concurrent/PriorityBlockingQueue$Itr",
            PriorityBlockingSpliterator => {
                "java/util/concurrent/PriorityBlockingQueue$PBQSpliterator"
            }
            Pool(kind) => kind.name(),
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            HttpFuture | HandledHttpFuture | MinimalHttpFuture | MinimalStage => Builtin::Concurrent(Completable),
            ShutdownOnFailure | ShutdownOnSuccess => Builtin::Concurrent(Scope),
            TimeUnit | FutureState | SubtaskState => Builtin::Enum,
            AtomicInteger | AtomicLong | Striped64 => Builtin::Number,
            IntegerFieldUpdaterImpl => Builtin::Concurrent(AtomicIntegerFieldUpdater),
            LongFieldUpdaterImpl => Builtin::Concurrent(AtomicLongFieldUpdater),
            ReferenceFieldUpdaterImpl => Builtin::Concurrent(AtomicReferenceFieldUpdater),
            LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator => {
                Builtin::Concurrent(Striped64)
            }
            QueuedSynchronizer | LongSynchronizer => Builtin::Concurrent(OwnableSynchronizer),
            MapSegment => Builtin::Concurrent(ReentrantLock),
            SyncFifoWaitQueue | SyncLifoWaitQueue => Builtin::Concurrent(SyncWaitQueue),
            LockFairSync | LockNonfairSync => Builtin::Concurrent(LockSync),
            ReadWriteFairSync | ReadWriteNonfairSync => Builtin::Concurrent(ReadWriteSync),
            ReadWriteSync => Builtin::Concurrent(LongSynchronizer),
            LockSync | SemaphoreSync => Builtin::Concurrent(QueuedSynchronizer),
            SemaphoreFair | SemaphoreNonfair => Builtin::Concurrent(SemaphoreSync),
            QueueingFuture => Builtin::Concurrent(FutureTask),
            LinkedBlockingQueue
            | LinkedBlockingDeque
            | ArrayBlockingQueue
            | LinkedTransferQueue
            | SynchronousQueue
            | DelayQueue
            | PriorityBlockingQueue => {
                Builtin::Collections(super::collections::Class::AbstractQueue)
            }
            ConcurrentLinkedDeque => {
                Builtin::Collections(super::collections::Class::AbstractCollection)
            }
            ThreadLocalRandom => Builtin::Collections(super::collections::Class::Random),
            Pool(kind) => kind.parent(),
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        match self {
            SubmissionPublisher => &[Builtin::Http(http::Class::FlowPublisher), Builtin::AutoCloseable],
            PublisherSubscription => &[Builtin::Http(http::Class::FlowSubscription), Builtin::Sam(super::sam::RUNNABLE), Builtin::Concurrent(AsyncMarker)],
            PublisherConsumer => &[Builtin::Http(http::Class::FlowSubscriber)],
            Scope => &[Builtin::AutoCloseable],
            ScopeImpl => &[Builtin::Concurrent(Scope)],
            ScopeConfigImpl => &[Builtin::Concurrent(ScopeConfig)],
            ScopeTimer | LoaderRunnable => &[Builtin::Sam(super::sam::RUNNABLE)],
            Subtask => &[Builtin::Sam(super::sam::SUPPLIER)],
            LegacySubtask | SubtaskImpl => &[
                Builtin::Concurrent(Subtask),
                Builtin::Sam(super::sam::RUNNABLE),
            ],
            RecoveryHandler => &[Builtin::Sam(super::sam::BI_FUNCTION)],
            JoinerImpl => &[Builtin::Concurrent(Joiner)],
            AsyncSupply | AsyncRun | AsyncStage => &[
                Builtin::Sam(super::sam::RUNNABLE),
                Builtin::Concurrent(AsyncMarker),
            ],
            Completable => &[Builtin::Concurrent(Future), Builtin::Concurrent(Stage)],
            AtomicBoolean
            | AtomicInteger
            | AtomicLong
            | AtomicLongArray
            | AtomicIntegerArray
            | AtomicReference
            | AtomicReferenceArray
            | LongAdder
            | DoubleAdder
            | LongAdderProxy
            | DoubleAdderProxy
            | LongAccumulator
            | DoubleAccumulator
            | LongAccumulatorProxy
            | DoubleAccumulatorProxy => &[Builtin::Serializable],
            ReentrantLock => &[Builtin::Concurrent(Lock), Builtin::Serializable],
            ReentrantReadWriteLock => &[Builtin::Concurrent(ReadWriteLock), Builtin::Serializable],
            ReadLock | WriteLock => &[Builtin::Concurrent(Lock), Builtin::Serializable],
            OwnableSynchronizer | QueuedSynchronizer | LongSynchronizer | Semaphore => &[Builtin::Serializable],
            LongCondition | LockCondition => &[Builtin::Concurrent(Condition), Builtin::Serializable],
            RunnableAdapter | ActionAdapter | CheckedActionAdapter | PrivilegedCallable | LoaderCallable => &[Builtin::Sam(super::sam::CALLABLE)],
            DefaultThreadFactory => &[Builtin::Sam(super::sam::THREAD_FACTORY)],
            DelayedExecutor | ExecutorService => &[Builtin::Sam(super::sam::EXECUTOR)],
            AbstractExecutorService => &[executor::EXECUTOR_SERVICE],
            RunnableFuture => &[
                Builtin::Sam(super::sam::RUNNABLE),
                Builtin::Concurrent(Future),
            ],
            FutureTask => &[executor::RUNNABLE_FUTURE],
            TimerTask | TimerWorker | TimerReaper => &[Builtin::Sam(super::sam::RUNNABLE)],
            TimerEntry => &[Builtin::Sam(super::sam::COMPARABLE)],
            StampedLock => &[Builtin::Serializable],
            StampedRead | StampedWrite => &[Builtin::Concurrent(Lock)],
            StampedBoth => &[Builtin::Concurrent(ReadWriteLock)],
            LinkedTransferQueue => &[Builtin::Concurrent(TransferQueue), Builtin::Serializable],
            TransferQueue => &[Builtin::Concurrent(BlockingQueue)],
            TransferIterator => &[Builtin::Collections(super::collections::Class::Iterator)],
            ExecutorCompletionService => &[Builtin::Concurrent(CompletionService)],
            BlockingQueue => &[Builtin::Collections(super::collections::Class::Queue)],
            BlockingDeque => &[
                Builtin::Concurrent(BlockingQueue),
                Builtin::Collections(super::collections::Class::Deque),
            ],
            LinkedBlockingDeque => &[Builtin::Concurrent(BlockingDeque), Builtin::Serializable],
            ConcurrentLinkedDeque => &[
                Builtin::Collections(super::collections::Class::Deque),
                Builtin::Serializable,
            ],
            SyncWaitQueue => &[Builtin::Serializable],
            LinkedBlockingQueue | ArrayBlockingQueue | SynchronousQueue => {
                &[Builtin::Concurrent(BlockingQueue), Builtin::Serializable]
            }
            ArrayQueueIterator
            | LinkedDequeIterator
            | LinkedDequeDescendingIterator
            | ConcurrentDequeIterator
            | ConcurrentDequeDescendingIterator
            | PriorityBlockingIterator => {
                &[Builtin::Collections(super::collections::Class::Iterator)]
            }
            ConcurrentDequeSpliterator | PriorityBlockingSpliterator => {
                &[Builtin::Collections(super::collections::Class::Spliterator)]
            }
            Delayed => &[Builtin::Sam(super::sam::COMPARABLE)],
            DelayQueue => &[Builtin::Concurrent(BlockingQueue)],
            PriorityBlockingQueue => &[Builtin::Concurrent(BlockingQueue), Builtin::Serializable],
            Pool(kind) => kind.interfaces(),
            _ => &[],
        }
    }

    pub fn access(self) -> u16 {
        match self {
            ShutdownOnFailure | ShutdownOnSuccess => PUBLIC | STATIC | FINAL,
            LegacySubtask | ScopeImpl | ScopeConfigImpl | ScopeTimer | SubtaskImpl | JoinerImpl => {
                FINAL
            }
            Scope | ScopeConfig | Subtask | Joiner | AsyncMarker | Future | Stage | Lock
            | ReadWriteLock | Condition | ExecutorService | RunnableFuture | BlockingQueue
            | Observer | TransferQueue | CompletionService | BlockingDeque | Delayed => PUBLIC | ABSTRACT | INTERFACE,
            StampedRead | StampedWrite | StampedBoth => FINAL,
            Striped64 => ABSTRACT,
            LongAdderProxy | DoubleAdderProxy | LongAccumulatorProxy | DoubleAccumulatorProxy => FINAL,
            BarrierGeneration => FINAL,
            LockSync | ReadWriteSync | SemaphoreSync => ABSTRACT,
            MapSegment | LockFairSync | LockNonfairSync | ReadWriteFairSync | ReadWriteNonfairSync => FINAL,
            SemaphoreFair | SemaphoreNonfair => FINAL,
            IntegerFieldUpdaterImpl | LongFieldUpdaterImpl | ReferenceFieldUpdaterImpl => FINAL,
            AtomicIntegerFieldUpdater | AtomicLongFieldUpdater | AtomicReferenceFieldUpdater => {
                PUBLIC | ABSTRACT
            }
            AbstractExecutorService | OwnableSynchronizer | QueuedSynchronizer | LongSynchronizer => PUBLIC | ABSTRACT,
            LongAdder | DoubleAdder | LongAccumulator | DoubleAccumulator => PUBLIC,
            Completable
            | AtomicBoolean
            | AtomicInteger
            | AtomicLong
            | AtomicLongArray
            | AtomicIntegerArray
            | AtomicMarkableReference
            | AtomicStampedReference
            | AtomicReference
            | AtomicReferenceArray
            | ReentrantLock
            | ReentrantReadWriteLock
            | ReadLock
            | WriteLock
            | LockCondition | LongCondition
            | FutureTask
            | CountDownLatch
            | CyclicBarrier
            | Phaser
            | Exchanger
            | Semaphore
            | StampedLock | Observable | ExecutorCompletionService
            | Timer
            | LinkedBlockingQueue
            | LinkedBlockingDeque
            | ConcurrentLinkedDeque
            | ArrayBlockingQueue
            | LinkedTransferQueue
            | SynchronousQueue
            | DelayQueue
            | PriorityBlockingQueue => PUBLIC,
            LockSupport | MinimalHttpFuture => PUBLIC | FINAL,
            TimerTask => PUBLIC | ABSTRACT,
            ThreadLocalRandom => PUBLIC | FINAL,
            TimerWorker => PUBLIC | FINAL,
            TimerEntry | TimerReaper => FINAL,
            HttpFuture
            | HandledHttpFuture
            | MinimalStage
            | RecoveryHandler
            | Listener
            | StagePair
            | LockQueue
            | LockWaiter
            | SynchronousWaiter
            | TransferIterator
            | ArrayQueueEntry
            | LinkedDequeNode
            | ConcurrentDequeNode
            | ConcurrentDequeSpliterator => FINAL,
            SyncWaitQueue | SyncFifoWaitQueue | SyncLifoWaitQueue => 0,
            ArrayQueueIterator | LinkedDequeIterator | LinkedDequeDescendingIterator => 0,
            ConcurrentDequeIterator | ConcurrentDequeDescendingIterator => PRIVATE,
            PriorityBlockingIterator | PriorityBlockingSpliterator => FINAL,
            TimeUnit | FutureState | SubtaskState => PUBLIC | FINAL | ENUM,
            Executors => PUBLIC,
            RunnableAdapter | ActionAdapter | CheckedActionAdapter | PrivilegedCallable | LoaderCallable | LoaderRunnable => FINAL,
            DefaultThreadFactory => 0,
            SubmissionPublisher => PUBLIC,
            PublisherSubscription | PublisherConsumer => FINAL,
            AsyncSupply | AsyncRun | AsyncStage | DelayedExecutor | QueueingFuture => FINAL,
            Pool(kind) => kind.access(),
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            ScopeImpl => structured::SCOPE_FIELDS,
            ScopeConfigImpl => &[PAYLOAD; 3],
            ScopeTimer => &[PAYLOAD, ValType::I64, ValType::I64],
            LegacySubtask | SubtaskImpl => structured::TASK_FIELDS,
            JoinerImpl => structured::JOINER_FIELDS,
            Completable => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            HttpFuture => &[
                ValType::Ref(RefType::EXTERNREF),
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::Ref(RefType::EXTERNREF),
            ],
            HandledHttpFuture => &[PAYLOAD],
            DelayedExecutor => &[PAYLOAD, ValType::I64],
            StagePair | AsyncStage => &[PAYLOAD, PAYLOAD, PAYLOAD],
            RecoveryHandler => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            Listener => &[
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::Ref(RefType::EXTERNREF),
            ],
            AtomicBoolean | AtomicInteger => &[ValType::I32],
            IntegerFieldUpdaterImpl | LongFieldUpdaterImpl => field_updater::FIELDS,
            ReferenceFieldUpdaterImpl => &[PAYLOAD; 4],
            LongAccumulatorProxy => &[ValType::I64, PAYLOAD, ValType::I64],
            DoubleAccumulatorProxy => &[ValType::F64, PAYLOAD, ValType::I64],
            AtomicLong | Striped64 | LongAdderProxy => &[ValType::I64],
            DoubleAdderProxy => &[ValType::F64],
            LongAccumulator | DoubleAccumulator => &[PAYLOAD, ValType::I64],
            AtomicMarkableReference | AtomicStampedReference => &[PAYLOAD, ValType::I32],
            AtomicReference | AtomicLongArray | AtomicIntegerArray | AtomicReferenceArray => {
                &[PAYLOAD]
            }
            TimeUnit => &[ValType::I64],
            ReentrantLock => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD],
            MapSegment => &[ValType::F32],
            ReentrantReadWriteLock => locks::READ_WRITE_FIELDS,
            ReadLock | WriteLock => locks::READ_WRITE_VIEW_FIELDS,
            OwnableSynchronizer => locks::SYNCHRONIZER_OWNER_FIELDS,
            LongSynchronizer => &[PAYLOAD, ValType::I64],
            ReadWriteSync => &[PAYLOAD],
            QueuedSynchronizer => locks::SYNCHRONIZER_FIELDS,
            Semaphore => locks::SEMAPHORE_FIELDS,
            LongCondition | LockCondition => &[PAYLOAD, PAYLOAD],
            LockQueue => &[PAYLOAD, PAYLOAD, ValType::I32],
            LockWaiter => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            RunnableAdapter | ActionAdapter | CheckedActionAdapter | PrivilegedCallable | LoaderCallable | LoaderRunnable => &[PAYLOAD, PAYLOAD],
            DefaultThreadFactory => thread_factory::FIELDS,
            FutureTask => future_task::FIELDS,
            CountDownLatch => count_down_latch::FIELDS,
            CyclicBarrier => cyclic_barrier::FIELDS,
            Phaser => phaser::FIELDS,
            BarrierGeneration => &[ValType::I32],
            Exchanger => synchronous_queue::EXCHANGER_FIELDS,
            Observable => &[PAYLOAD, ValType::I32],
            ExecutorCompletionService => &[PAYLOAD, PAYLOAD],
            StampedLock => &[PAYLOAD, ValType::I64, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            StampedRead | StampedWrite | StampedBoth => &[PAYLOAD],
            Timer => timer::TIMER_FIELDS,
            TimerTask => timer::TASK_FIELDS,
            TimerWorker => timer::WORKER_FIELDS,
            TimerEntry => timer::ENTRY_FIELDS,
            TimerReaper => timer::REAPER_FIELDS,
            SubmissionPublisher => publisher::FIELDS,
            PublisherSubscription => publisher::SUB_FIELDS,
            PublisherConsumer => &[PAYLOAD, PAYLOAD, PAYLOAD],
            AsyncSupply | AsyncRun => &[PAYLOAD, PAYLOAD, ValType::Ref(RefType::FUNCREF)],
            QueueingFuture => &[PAYLOAD, PAYLOAD],
            LinkedBlockingQueue => blocking_queue::FIELDS,
            LinkedBlockingDeque => linked_blocking_deque::FIELDS,
            ConcurrentLinkedDeque => linked_blocking_deque::unbounded::FIELDS,
            LinkedDequeNode | ConcurrentDequeNode => linked_blocking_deque::NODE_FIELDS,
            LinkedDequeIterator
            | LinkedDequeDescendingIterator
            | ConcurrentDequeIterator
            | ConcurrentDequeDescendingIterator => linked_blocking_deque::CURSOR_FIELDS,
            ConcurrentDequeSpliterator => super::collections::concurrent_queue::split::FIELDS,
            ArrayBlockingQueue => array_blocking_queue::FIELDS,
            ArrayQueueEntry => array_blocking_queue::ENTRY_FIELDS,
            ArrayQueueIterator => array_blocking_queue::ITERATOR_FIELDS,
            LinkedTransferQueue | SynchronousQueue => synchronous_queue::QUEUE_FIELDS,
            SynchronousWaiter => synchronous_queue::WAITER_FIELDS,
            TransferIterator => &[PAYLOAD; 4],
            DelayQueue => delay_queue::FIELDS,
            PriorityBlockingQueue => priority_blocking_queue::FIELDS,
            PriorityBlockingIterator => priority_blocking_queue::ITERATOR_FIELDS,
            PriorityBlockingSpliterator => priority_blocking_queue::SPLITERATOR_FIELDS,
            Pool(kind) => kind.fields(),
            _ => &[],
        }
    }
}

pub(super) const ATOMIC_VALUE: u32 = 0;
const TASK: u32 = 5;
const REQUEST: u32 = 6;
const RESPONSE: u32 = 7;
const BYTE_ARRAY: u32 = 8;
const DELIVERY: u32 = 10;
const EXTERN_HEAP: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::Extern,
};

const COMPLETABLE: &str = "()Ljava/util/concurrent/CompletableFuture;";
const OBJECT: &str = "()Ljava/lang/Object;";
const STAGE_FUNCTION: &str =
    "(Ljava/util/function/Function;)Ljava/util/concurrent/CompletionStage;";
const FUTURE_FUNCTION: &str =
    "(Ljava/util/function/Function;)Ljava/util/concurrent/CompletableFuture;";
const STAGE_CONSUMER: &str =
    "(Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletionStage;";
const FUTURE_CONSUMER: &str =
    "(Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletableFuture;";
const STAGE_RUNNABLE: &str = "(Ljava/lang/Runnable;)Ljava/util/concurrent/CompletionStage;";
const FUTURE_RUNNABLE: &str = "(Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture;";
const STAGE_BI_FUNCTION: &str =
    "(Ljava/util/function/BiFunction;)Ljava/util/concurrent/CompletionStage;";
const FUTURE_BI_FUNCTION: &str =
    "(Ljava/util/function/BiFunction;)Ljava/util/concurrent/CompletableFuture;";
const STAGE_BI_CONSUMER: &str =
    "(Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletionStage;";
const FUTURE_BI_CONSUMER: &str =
    "(Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletableFuture;";
#[derive(Clone, Copy)]
enum Operation {
    Constructor,
    Aggregate(bool),
    Completed(bool),
    StageFactory(bool),
    StageRelay(Class),
    NewMinimal,
    Dependents,
    Display(bool),
    Complete(bool),
    Obtrude(bool),
    RejectOperation,
    NewIncomplete(bool),
    Copy,
    Schedule(Class, bool, bool),
    RunAsync(bool),
    SubmitStage(i32, bool),
    ResumeStage,
    ApplyRecovery,
    Timeout(bool),
    Delayed(bool),
    ExecuteDelayed,
    DefaultExecutor,
    Cancel,
    Done,
    Exceptional,
    Cancelled,
    Get,
    GetTimed,
    Join,
    GetNow,
    Identity,
    Stage(i32),
    Pair(i32),
    Unit(time_unit::Method),
    Inspect(Class, future_state::Query),
    StateValues,
    StateValueOf,
    UnitValues,
    UnitValueOf,
    Atomic(atomic_boolean::Method, u16),
    AtomicNumber(atomic_integer::Method),
    FieldUpdater(field_updater::Method),
    AtomicArray(atomic_array::Method),
    Adder(adder::Method),
    AtomicPair(atomic_pair::Method),
    AtomicReference(atomic_reference::Method),
    AtomicReferenceArray(atomic_reference_array::Method),
    Lock(locks::Method),
    LockSupport(lock_support::Method),
    ThreadFactory(thread_factory::Method),
    ThreadRandom(thread_random::Method),
    Executor(executor::Method),
    Structured(structured::Method),
    FutureTask(future_task::Method),
    Latch(count_down_latch::Method),
    Barrier(cyclic_barrier::Method),
    Phaser(phaser::Method),
    Timer(timer::Method),
    Stamped(stamped::Method),
    Services(services::Method),
    Publisher(publisher::Method),
    QueueBulk(super::collections::Method),
    BlockingQueue(blocking_queue::Method),
    BlockingDeque(linked_blocking_deque::Method),
    ConcurrentDeque(linked_blocking_deque::unbounded::Method),
    ArrayQueue(array_blocking_queue::Method),
    SynchronousQueue(synchronous_queue::Method),
    DelayQueue(delay_queue::Method),
    PriorityBlocking(priority_blocking_queue::Method),
    ThreadPool(thread_pool::Method),
}

use Operation as Op;
use atomic_boolean::Method as Atomic;

pub(super) struct Method {
    pub flags: u16,
    operation: Operation,
}

fn restricted_stage_method(name: &str) -> bool {
    matches!(name, "get" | "getNow" | "join" | "resultNow" | "exceptionNow" | "state"
        | "complete" | "completeExceptionally" | "cancel" | "obtrudeValue" | "obtrudeException"
        | "isDone" | "isCancelled" | "isCompletedExceptionally" | "getNumberOfDependents"
        | "completeAsync" | "orTimeout" | "completeOnTimeout")
}

impl Method {
    runtime_methods! {
        class, _name, _descriptor => Op;
            (Completable, "completedStage", "(Ljava/lang/Object;)Ljava/util/concurrent/CompletionStage;") => Op::StageFactory(false),
            (Completable, "failedStage", "(Ljava/lang/Throwable;)Ljava/util/concurrent/CompletionStage;") => Op::StageFactory(true),
            (Completable, "minimalCompletionStage", "()Ljava/util/concurrent/CompletionStage;") => Op::StageRelay(MinimalStage),
            (MinimalStage, "toCompletableFuture", COMPLETABLE) => Op::StageRelay(Completable),
            (MinimalStage, "newIncompleteFuture", COMPLETABLE) => Op::NewMinimal,
            (Completable, "getNumberOfDependents", "()I") => Op::Dependents,
            (Completable | FutureTask, "toString", "()Ljava/lang/String;") => Op::Display(class == FutureTask),
            (Completable, "obtrudeValue", "(Ljava/lang/Object;)V") => Op::Obtrude(false),
            (Completable, "obtrudeException", "(Ljava/lang/Throwable;)V") => Op::Obtrude(true),
            (HttpFuture | HandledHttpFuture | MinimalHttpFuture, "obtrudeValue", "(Ljava/lang/Object;)V") => Op::RejectOperation,
            (HttpFuture | HandledHttpFuture | MinimalHttpFuture, "obtrudeException", "(Ljava/lang/Throwable;)V") => Op::RejectOperation,
            (Completable, "newIncompleteFuture", COMPLETABLE) => Op::NewIncomplete(false),
            (HttpFuture | HandledHttpFuture | MinimalHttpFuture, "newIncompleteFuture", COMPLETABLE) => Op::NewIncomplete(true),
            (Completable, "copy", COMPLETABLE) => Op::Copy,
            (Completable, "orTimeout", "(JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/CompletableFuture;") => Op::Timeout(false),
            (Completable, "completeOnTimeout", "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/CompletableFuture;") => Op::Timeout(true),
            (Completable, "delayedExecutor", "(JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/Executor;") => Op::Delayed(false),
            (Completable, "delayedExecutor", "(JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/Executor;") => Op::Delayed(true),
            (DelayedExecutor, "execute", "(Ljava/lang/Runnable;)V") => Op::ExecuteDelayed,
            (RecoveryHandler, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Op::ApplyRecovery,
            (AsyncStage, "run", "()V") => Op::ResumeStage,
            (AsyncSupply, "run", "()V") => Op::RunAsync(true),
            (AsyncRun, "run", "()V") => Op::RunAsync(false),
            (Completable, "defaultExecutor", "()Ljava/util/concurrent/Executor;") => Op::DefaultExecutor,
            (Completable, "completeAsync", "(Ljava/util/function/Supplier;)Ljava/util/concurrent/CompletableFuture;") => Op::Schedule(AsyncSupply, true, false),
            (Completable, "completeAsync", "(Ljava/util/function/Supplier;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletableFuture;") => Op::Schedule(AsyncSupply, true, true),
            (Completable, "supplyAsync", "(Ljava/util/function/Supplier;)Ljava/util/concurrent/CompletableFuture;") => Op::Schedule(AsyncSupply, false, false),
            (Completable, "supplyAsync", "(Ljava/util/function/Supplier;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletableFuture;") => Op::Schedule(AsyncSupply, false, true),
            (Completable, "runAsync", FUTURE_RUNNABLE) => Op::Schedule(AsyncRun, false, false),
            (Completable, "runAsync", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)Ljava/util/concurrent/CompletableFuture;") => Op::Schedule(AsyncRun, false, true),
            (Completable, "<init>", "()V") => Op::Constructor,
            (Completable, "allOf", "([Ljava/util/concurrent/CompletableFuture;)Ljava/util/concurrent/CompletableFuture;") => Op::Aggregate(false),
            (Completable, "anyOf", "([Ljava/util/concurrent/CompletableFuture;)Ljava/util/concurrent/CompletableFuture;") => Op::Aggregate(true),
            (Completable, "completedFuture", "(Ljava/lang/Object;)Ljava/util/concurrent/CompletableFuture;") => Op::Completed(false),
            (Completable, "failedFuture", "(Ljava/lang/Throwable;)Ljava/util/concurrent/CompletableFuture;") => Op::Completed(true),
            (Completable, "complete", "(Ljava/lang/Object;)Z") => Op::Complete(false),
            (Completable, "completeExceptionally", "(Ljava/lang/Throwable;)Z") => Op::Complete(true),
            (Future | Completable | FutureTask, "state", "()Ljava/util/concurrent/Future$State;") => Op::Inspect(class, future_state::Query::State),
            (Future | Completable | FutureTask, "resultNow", OBJECT) => Op::Inspect(class, future_state::Query::Result),
            (Future | Completable | FutureTask, "exceptionNow", "()Ljava/lang/Throwable;") => Op::Inspect(class, future_state::Query::Exception),
            (FutureState, "values", "()[Ljava/util/concurrent/Future$State;") => Op::StateValues,
            (FutureState, "valueOf", "(Ljava/lang/String;)Ljava/util/concurrent/Future$State;") => Op::StateValueOf,
            (Future | Completable, "cancel", "(Z)Z") => Op::Cancel,
            (Future | Completable, "isDone", "()Z") => Op::Done,
            (Future | Completable, "isCancelled", "()Z") => Op::Cancelled,
            (Completable, "isCompletedExceptionally", "()Z") => Op::Exceptional,
            (Future | Completable, "get", OBJECT) => Op::Get,
            (Future | Completable, "get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;") => Op::GetTimed,
            (Completable, "join", OBJECT) => Op::Join,
            (Completable, "getNow", "(Ljava/lang/Object;)Ljava/lang/Object;") => Op::GetNow,
            (Stage | Completable, "toCompletableFuture", COMPLETABLE) => Op::Identity,
            (Stage | Completable, "thenCombine", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/BiFunction;)Ljava/util/concurrent/CompletionStage;") => Op::Pair(COMBINE),
            (Completable, "thenCombine", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/BiFunction;)Ljava/util/concurrent/CompletableFuture;") => Op::Pair(COMBINE),
            (Stage | Completable, "thenAcceptBoth", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletionStage;") => Op::Pair(ACCEPT_BOTH),
            (Completable, "thenAcceptBoth", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/BiConsumer;)Ljava/util/concurrent/CompletableFuture;") => Op::Pair(ACCEPT_BOTH),
            (Stage | Completable, "runAfterBoth", "(Ljava/util/concurrent/CompletionStage;Ljava/lang/Runnable;)Ljava/util/concurrent/CompletionStage;") => Op::Pair(RUN_BOTH),
            (Completable, "runAfterBoth", "(Ljava/util/concurrent/CompletionStage;Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture;") => Op::Pair(RUN_BOTH),
            (Stage | Completable, "applyToEither", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/Function;)Ljava/util/concurrent/CompletionStage;") => Op::Pair(APPLY_EITHER),
            (Completable, "applyToEither", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/Function;)Ljava/util/concurrent/CompletableFuture;") => Op::Pair(APPLY_EITHER),
            (Stage | Completable, "acceptEither", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletionStage;") => Op::Pair(ACCEPT_EITHER),
            (Completable, "acceptEither", "(Ljava/util/concurrent/CompletionStage;Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletableFuture;") => Op::Pair(ACCEPT_EITHER),
            (Stage | Completable, "runAfterEither", "(Ljava/util/concurrent/CompletionStage;Ljava/lang/Runnable;)Ljava/util/concurrent/CompletionStage;") => Op::Pair(RUN_EITHER),
            (Completable, "runAfterEither", "(Ljava/util/concurrent/CompletionStage;Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture;") => Op::Pair(RUN_EITHER),
            (Stage | Completable, "thenApply", STAGE_FUNCTION) => Op::Stage(APPLY),
            (Completable, "thenApply", FUTURE_FUNCTION) => Op::Stage(APPLY),
            (Stage | Completable, "thenAccept", STAGE_CONSUMER) => Op::Stage(ACCEPT),
            (Completable, "thenAccept", FUTURE_CONSUMER) => Op::Stage(ACCEPT),
            (Stage | Completable, "thenRun", STAGE_RUNNABLE) => Op::Stage(RUN),
            (Completable, "thenRun", FUTURE_RUNNABLE) => Op::Stage(RUN),
            (Stage | Completable, "thenCompose", STAGE_FUNCTION) => Op::Stage(COMPOSE),
            (Completable, "thenCompose", FUTURE_FUNCTION) => Op::Stage(COMPOSE),
            (Stage | Completable, "exceptionally", STAGE_FUNCTION) => Op::Stage(RECOVER),
            (Completable, "exceptionally", FUTURE_FUNCTION) => Op::Stage(RECOVER),
            (Stage | Completable, "exceptionallyCompose", STAGE_FUNCTION) => Op::Stage(RECOVER_COMPOSE),
            (Completable, "exceptionallyCompose", FUTURE_FUNCTION) => Op::Stage(RECOVER_COMPOSE),
            (Stage | Completable, "handle", STAGE_BI_FUNCTION) => Op::Stage(HANDLE),
            (Completable, "handle", FUTURE_BI_FUNCTION) => Op::Stage(HANDLE),
            (Stage | Completable, "whenComplete", STAGE_BI_CONSUMER) => Op::Stage(OBSERVE),
            (Completable, "whenComplete", FUTURE_BI_CONSUMER) => Op::Stage(OBSERVE),
            (TimeUnit, "toChronoUnit", "()Ljava/time/temporal/ChronoUnit;") => Op::Unit(time_unit::Method::ToChrono),
            (TimeUnit, "of", "(Ljava/time/temporal/ChronoUnit;)Ljava/util/concurrent/TimeUnit;") => Op::Unit(time_unit::Method::FromChrono),
            (TimeUnit, "toNanos", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::NANO)),
            (TimeUnit, "toMicros", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::MICRO)),
            (TimeUnit, "toMillis", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::MILLI)),
            (TimeUnit, "toSeconds", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::SECOND)),
            (TimeUnit, "toMinutes", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::MINUTE)),
            (TimeUnit, "toHours", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::HOUR)),
            (TimeUnit, "toDays", "(J)J") => Op::Unit(time_unit::Method::To(time_unit::DAY)),
            (TimeUnit, "convert", "(JLjava/util/concurrent/TimeUnit;)J") => Op::Unit(time_unit::Method::FromUnit),
            (TimeUnit, "convert", "(Ljava/time/Duration;)J") => Op::Unit(time_unit::Method::FromDuration),
            (TimeUnit, "timedWait", "(Ljava/lang/Object;J)V") => Op::Unit(time_unit::Method::Wait),
            (TimeUnit, "timedJoin", "(Ljava/lang/Thread;J)V") => Op::Unit(time_unit::Method::Join),
            (TimeUnit, "sleep", "(J)V") => Op::Unit(time_unit::Method::Sleep),
            (TimeUnit, "values", "()[Ljava/util/concurrent/TimeUnit;") => Op::UnitValues,
            (TimeUnit, "valueOf", "(Ljava/lang/String;)Ljava/util/concurrent/TimeUnit;") => Op::UnitValueOf,
            (AtomicBoolean, "<init>", "()V") => Op::Constructor,
            (AtomicBoolean, "<init>", "(Z)V") => Op::Atomic(Atomic::Initialize, 8),
            (AtomicBoolean, "get", "()Z") => Op::Atomic(Atomic::Read, 8),
            (AtomicBoolean, "getPlain" | "getOpaque" | "getAcquire", "()Z") => Op::Atomic(Atomic::Read, 9),
            (AtomicBoolean, "set" | "lazySet", "(Z)V") => Op::Atomic(Atomic::Write, 8),
            (AtomicBoolean, "setPlain" | "setOpaque" | "setRelease", "(Z)V") => Op::Atomic(Atomic::Write, 9),
            (AtomicBoolean, "getAndSet", "(Z)Z") => Op::Atomic(Atomic::Exchange, 8),
            (AtomicBoolean, "compareAndSet", "(ZZ)Z") => Op::Atomic(Atomic::CompareAndSet, 8),
            (AtomicBoolean, "weakCompareAndSet", "(ZZ)Z") => Op::Atomic(Atomic::WeakCompareAndSet, 8),
            (AtomicBoolean, "weakCompareAndSetPlain", "(ZZ)Z") => Op::Atomic(Atomic::WeakCompareAndSet, 9),
            (AtomicBoolean, "weakCompareAndSetVolatile" | "weakCompareAndSetAcquire" | "weakCompareAndSetRelease", "(ZZ)Z") => Op::Atomic(Atomic::CompareAndSet, 9),
            (AtomicBoolean, "compareAndExchange" | "compareAndExchangeAcquire" | "compareAndExchangeRelease", "(ZZ)Z") => Op::Atomic(Atomic::CompareAndExchange, 9),
            (AtomicBoolean, "toString", "()Ljava/lang/String;") => Op::Atomic(Atomic::Text, 8),
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if class == MinimalStage && restricted_stage_method(name) {
            let base = Self::find(Completable, name, descriptor)?;
            return Some(Self { flags: base.flags, operation: Op::RejectOperation });
        }
        let operation = Self::operation(class, name, descriptor)
            .or_else(|| queue_bulk::Method::operation(class, name, descriptor).map(Op::QueueBulk))
            .or_else(|| {
                if !matches!(class, Stage | Completable) || !name.ends_with("Async") {
                    return None;
                }
                async_task::methods(class)
                    .find(|e| e.0 == name && e.1 == descriptor)
                    .map(|e| Op::SubmitStage(e.2, e.3))
            })
            .or_else(|| adder::Method::operation(class, name, descriptor).map(Op::Adder))
            .or_else(|| atomic_pair::Method::operation(class, name, descriptor).map(Op::AtomicPair))
            .or_else(|| atomic_integer::Method::find(class, name, descriptor).map(Op::AtomicNumber))
            .or_else(|| field_updater::Method::find(class, name, descriptor).map(Op::FieldUpdater))
            .or_else(|| atomic_array::Method::find(class, name, descriptor).map(Op::AtomicArray))
            .or_else(|| {
                atomic_reference::Method::find(class, name, descriptor).map(Op::AtomicReference)
            })
            .or_else(|| {
                atomic_reference_array::Method::operation(class, name, descriptor)
                    .map(Op::AtomicReferenceArray)
            })
            .or_else(|| locks::Method::find(class, name, descriptor).map(Op::Lock))
            .or_else(|| {
                lock_support::Method::operation(class, name, descriptor).map(Op::LockSupport)
            })
            .or_else(|| {
                thread_factory::Method::operation(class, name, descriptor).map(Op::ThreadFactory)
            })
            .or_else(|| executor::Method::operation(class, name, descriptor).map(Op::Executor))
            .or_else(|| structured::Method::operation(class, name, descriptor).map(Op::Structured))
            .or_else(|| {
                structured::legacy::Method::operation(class, name, descriptor)
                    .map(structured::Method::Legacy)
                    .map(Op::Structured)
            })
            .or_else(|| future_task::Method::operation(class, name, descriptor).map(Op::FutureTask))
            .or_else(|| phaser::Method::operation(class, name, descriptor).map(Op::Phaser))
            .or_else(|| cyclic_barrier::Method::operation(class, name, descriptor).map(Op::Barrier))
            .or_else(|| count_down_latch::Method::operation(class, name, descriptor).map(Op::Latch))
            .or_else(|| publisher::Method::operation(class, name, descriptor).map(Op::Publisher))
            .or_else(|| services::Method::operation(class, name, descriptor).map(Op::Services))
            .or_else(|| stamped::Method::operation(class, name, descriptor).map(Op::Stamped))
            .or_else(|| timer::Method::operation(class, name, descriptor).map(Op::Timer))
            .or_else(|| {
                blocking_queue::Method::operation(class, name, descriptor).map(Op::BlockingQueue)
            })
            .or_else(|| {
                linked_blocking_deque::Method::operation(class, name, descriptor)
                    .map(Op::BlockingDeque)
            })
            .or_else(|| {
                array_blocking_queue::Method::operation(class, name, descriptor).map(Op::ArrayQueue)
            })
            .or_else(|| {
                synchronous_queue::Method::operation(class, name, descriptor)
                    .map(Op::SynchronousQueue)
            })
            .or_else(|| delay_queue::Method::operation(class, name, descriptor).map(Op::DelayQueue))
            .or_else(|| {
                priority_blocking_queue::Method::operation(class, name, descriptor)
                    .map(Op::PriorityBlocking)
            })
            .or_else(|| {
                linked_blocking_deque::unbounded::Method::operation(class, name, descriptor)
                    .map(Op::ConcurrentDeque)
            })
            .or_else(|| {
                thread_random::Method::operation(class, name, descriptor).map(Op::ThreadRandom)
            })
            .or_else(|| thread_pool::Method::find(class, name, descriptor).map(Op::ThreadPool))?;
        let flags = if matches!(operation, Op::Adder(method) if method.is_serialization_hook()) {
            PRIVATE
        } else if matches!(operation, Op::Inspect(..))
            || (class == Stage && matches!(operation,
                Op::Stage(RECOVER_COMPOSE) | Op::SubmitStage(RECOVER | RECOVER_COMPOSE, _)))
        {
            PUBLIC
        } else if matches!(class, Future | Stage | Lock | ReadWriteLock | Condition) {
            PUBLIC | ABSTRACT
        } else if let Op::Lock(method) = operation {
            method.flags()
        } else if let Op::ThreadFactory(method) = operation {
            method.flags()
        } else if let Op::ThreadRandom(method) = operation {
            method.flags()
        } else if let Op::Executor(method) = operation {
            method.flags()
        } else if let Op::Structured(method) = operation {
            method.flags(class)
        } else if let Op::FutureTask(method) = operation {
            method.flags()
        } else if let Op::BlockingQueue(method) = operation {
            method.flags()
        } else if let Op::BlockingDeque(method) = operation {
            method.flags()
        } else if let Op::SynchronousQueue(method) = operation {
            method.flags()
        } else if let Op::DelayQueue(method) = operation {
            method.flags()
        } else if let Op::PriorityBlocking(method) = operation {
            method.flags()
        } else if let Op::ThreadPool(method) = operation {
            method.flags()
        } else if let Op::Services(method) = operation {
            method.flags()
        } else if let Op::Stamped(method) = operation {
            method.flags()
        } else if let Op::Timer(method) = operation {
            method.flags()
        } else if let Op::Atomic(method, _) = operation {
            method.flags()
        } else if let Op::AtomicNumber(method) = operation {
            method.flags()
        } else if let Op::Phaser(method) = operation {
            method.flags()
        } else if let Op::FieldUpdater(method) = operation {
            method.flags()
        } else if let Op::AtomicArray(method) = operation {
            method.flags()
        } else if let Op::AtomicReference(method) = operation {
            method.flags()
        } else if let Op::AtomicReferenceArray(method) = operation {
            method.flags()
        } else if class == Completable && descriptor.ends_with(")Ljava/util/concurrent/CompletionStage;")
            && matches!(operation, Op::Stage(_) | Op::Pair(_))
        {
            PUBLIC | crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
        } else if matches!(operation, Op::Aggregate(_)) {
            PUBLIC | STATIC | crate::java::classfile::VARARGS
        } else if matches!(
            operation,
            Op::Delayed(_)
                | Op::Schedule(_, false, _)
                | Op::StageFactory(_)
                | Op::Completed(_)
                | Op::Unit(time_unit::Method::FromChrono)
                | Op::StateValues
                | Op::StateValueOf
                | Op::UnitValues
                | Op::UnitValueOf
                | Op::LockSupport(_)
        ) {
            PUBLIC | STATIC
        } else {
            PUBLIC
        };
        Some(Self { flags, operation })
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain((class == MinimalStage).then(|| Self::operation_signatures(Completable))
                .into_iter().flatten().filter(|(name, _)| restricted_stage_method(name)))
            .chain(queue_bulk::Method::operation_signatures(class))
            .chain(async_task::methods(class).map(|e| (e.0, e.1)))
            .chain(adder::Method::operation_signatures(class))
            .chain(atomic_pair::Method::operation_signatures(class))
            .chain(atomic_integer::Method::signatures(class))
            .chain(field_updater::Method::signatures(class))
            .chain(atomic_array::Method::signatures(class))
            .chain(atomic_reference::Method::signatures(class))
            .chain(atomic_reference_array::Method::operation_signatures(class))
            .chain(locks::Method::signatures(class))
            .chain(lock_support::Method::signatures(class))
            .chain(thread_factory::Method::operation_signatures(class))
            .chain(thread_random::Method::operation_signatures(class))
            .chain(executor::Method::operation_signatures(class))
            .chain(structured::Method::operation_signatures(class))
            .chain(structured::legacy_signatures(class))
            .chain(future_task::Method::operation_signatures(class))
            .chain(count_down_latch::Method::operation_signatures(class))
            .chain(cyclic_barrier::Method::operation_signatures(class))
            .chain(phaser::Method::operation_signatures(class))
            .chain(services::Method::operation_signatures(class))
            .chain(publisher::Method::operation_signatures(class))
            .chain(stamped::Method::operation_signatures(class))
            .chain(timer::Method::operation_signatures(class))
            .chain(blocking_queue::Method::operation_signatures(class))
            .chain(linked_blocking_deque::Method::operation_signatures(class))
            .chain(array_blocking_queue::Method::operation_signatures(class))
            .chain(synchronous_queue::Method::operation_signatures(class))
            .chain(delay_queue::Method::operation_signatures(class))
            .chain(priority_blocking_queue::Method::operation_signatures(class))
            .chain(linked_blocking_deque::unbounded::Method::signatures(class))
            .chain(thread_pool::Method::signatures(class))
    }

    pub(super) fn available(&self, release: u16) -> bool {
        !matches!(self.operation, Op::Structured(structured::Method::Legacy(_)) if release != 21)
    }

    pub(super) fn access(&self, release: u16) -> u16 {
        if release == 21
            && matches!(
                self.operation,
                Op::Structured(structured::Method::Fork(false) | structured::Method::Close)
            )
        {
            return self.flags & !ABSTRACT;
        }
        self.flags
    }

    pub fn since(&self) -> u16 {
        match self.operation {
            Op::Publisher(_) => 9,
            Op::StageFactory(_) | Op::StageRelay(_) | Op::NewMinimal | Op::NewIncomplete(_)
            | Op::Copy
            | Op::Timeout(_)
            | Op::Delayed(_)
            | Op::ExecuteDelayed
            | Op::DefaultExecutor
            | Op::Schedule(_, true, _)
            | Op::Completed(true) => 9,
            Op::Inspect(..) | Op::StateValues | Op::StateValueOf => 19,
            Op::Stage(RECOVER_COMPOSE) | Op::SubmitStage(RECOVER | RECOVER_COMPOSE, _) => 12,
            Op::ThreadRandom(thread_random::Method::Floating { wide: false, .. }) => 17,
            Op::Unit(method) => method.since(),
            Op::Atomic(_, release) => release,
            Op::AtomicNumber(method) => method.since(),
            Op::AtomicArray(method) => method.since(),
            Op::AtomicReference(method) => method.since(),
            Op::AtomicReferenceArray(method) => method.since(),
            Op::Stamped(method) => method.since(),
            Op::LockSupport(method) => method.since(),
            Op::Executor(method) => method.since(),
            Op::PriorityBlocking(method) => method.since(),
            Op::ThreadPool(method) => method.since(),
            Op::Structured(method) => method.since(),
            _ => 8,
        }
    }

    pub(super) fn backing_monitor(&self) -> Option<u32> {
        match self.operation {
            Op::Stamped(method) => method.monitor(),
            Op::Publisher(method) => method.lock(),
            Op::BlockingQueue(method) => method.lock(),
            Op::SynchronousQueue(method) => method.lock(),
            Op::DelayQueue(method) => method.lock(),
            Op::PriorityBlocking(method) => method.lock(),
            Op::Latch(method) => method.lock(),
            Op::Barrier(method) => method.lock(),
            Op::Phaser(method) => method.lock(),
            Op::ThreadPool(method) => method.lock(),
            _ => None,
        }
    }

    pub(super) fn queue_guard(&self) -> Option<array_blocking_queue::Guard> {
        match self.operation {
            Op::ArrayQueue(method) => method.guard(),
            Op::BlockingDeque(method) => method.guard(),
            _ => None,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        if self.access(linker.classes.target_release()) & ABSTRACT != 0 {
            code.extend([W::Unreachable, W::End]);
            return Ok(Body::new([], code));
        }
        match self.operation {
            Op::QueueBulk(method) => return method.emit(class, linker, code),
            Op::Constructor => {}
            Op::Atomic(method, _) => locals = method.emit(class, linker, &mut code),
            Op::AtomicNumber(method) => locals = method.emit(class, linker, &mut code)?,
            Op::AtomicArray(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Adder(method) => locals = method.emit(class, linker, &mut code)?,
            Op::AtomicPair(method) => method.emit(class, linker, &mut code)?,
            Op::AtomicReference(method) => locals = method.emit(class, linker, &mut code)?,
            Op::FieldUpdater(method) => locals = method.emit(class, linker, &mut code)?,
            Op::AtomicReferenceArray(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Lock(method) => locals = method.emit(class, linker, &mut code)?,
            Op::LockSupport(method) => locals = method.emit(linker, &mut code),
            Op::ThreadFactory(method) => locals = method.emit(class, linker, &mut code)?,
            Op::ThreadRandom(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Executor(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Structured(method) => locals = method.emit(class, linker, &mut code)?,
            Op::FutureTask(method) => locals = method.emit(class, linker, &mut code)?,
            Op::BlockingQueue(method) => locals = method.emit(class, linker, &mut code)?,
            Op::BlockingDeque(method) => locals = method.emit(class, linker, &mut code)?,
            Op::ConcurrentDeque(method) => locals = method.emit(class, linker, &mut code)?,
            Op::ArrayQueue(method) => locals = method.emit(class, linker, &mut code)?,
            Op::SynchronousQueue(method) => locals = method.emit(class, linker, &mut code)?,
            Op::DelayQueue(method) => locals = method.emit(class, linker, &mut code)?,
            Op::PriorityBlocking(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Latch(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Barrier(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Phaser(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Publisher(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Services(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Stamped(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Timer(method) => locals = method.emit(class, linker, &mut code)?,
            Op::ThreadPool(method) => locals = method.emit(class, linker, &mut code)?,
            Op::Identity => code.push(W::LocalGet(0)),
            Op::Inspect(owner, query) => locals = query.emit(owner, class, linker, &mut code)?,
            Op::StateValues => enums::values(Builtin::Concurrent(FutureState), linker, &mut code)?,
            Op::StateValueOf => {
                enums::value_of(Builtin::Concurrent(FutureState), linker, &mut code)
            }
            Op::UnitValues => enums::values(Builtin::Concurrent(TimeUnit), linker, &mut code)?,
            Op::UnitValueOf => enums::value_of(Builtin::Concurrent(TimeUnit), linker, &mut code),
            Op::Unit(method) => locals = method.emit(class, linker, &mut code)?,
            Op::DefaultExecutor => async_task::common(class, linker, &mut code)?,
            Op::Schedule(task, existing, explicit) => {
                locals = async_task::schedule(class, task, existing, explicit, linker, &mut code)?
            }
            Op::RunAsync(supply) => locals = async_task::run(class, supply, linker, &mut code)?,
            Op::Aggregate(any) => locals = stages::aggregate(any, linker, &mut code)?,
            Op::Dependents => {
                locals.extend([PAYLOAD, ValType::I32]);
                future_display::count(class, linker, &mut code);
                code.push(W::LocalGet(2));
            }
            Op::Display(task) => {
                locals.extend([PAYLOAD, ValType::I32]);
                future_display::text(class, task, linker, &mut code)?;
            }
            Op::NewMinimal => code.push(W::StructNewDefault(linker.builtin_instance(Builtin::Concurrent(MinimalStage)))),
            Op::StageRelay(target) => {
                locals.extend([PAYLOAD, PAYLOAD]);
                stages::attach_to(RELAY, Some(target), linker, &mut code)?;
            }
            Op::Completed(failure) | Op::StageFactory(failure) => {
                let target = if matches!(self.operation, Op::StageFactory(_)) { MinimalStage } else { Completable };
                initial_state(failure, 0, linker, &mut code);
                code.push(W::LocalGet(0));
                empty_links(&mut code);
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::Concurrent(target)),
                ));
            }
            Op::RejectOperation => code.extend(exceptions::throw_new(
                linker.exception(Builtin::UnsupportedOperationException),
            )),
            Op::Obtrude(failure) => {
                if failure {
                    nonnull(1, linker, &mut code);
                }
                linker.future_refresh();
                code.extend([W::LocalGet(0), cast(class)]);
                completion_state(failure, 1, linker, &mut code);
                code.extend([
                    set(class, STATE),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, OUTCOME),
                    W::LocalGet(0),
                    cast(class),
                    W::Call(linker.import(Import::FutureNotify)),
                ]);
            }
            Op::NewIncomplete(http) => {
                let target = if http { MinimalHttpFuture } else { Completable };
                let target = linker.builtin_instance(Builtin::Concurrent(target));
                code.push(W::StructNewDefault(target));
                if http && linker.classes.target_release() >= 16 {
                    locals.push(PAYLOAD);
                    code.extend([W::LocalTee(1), cast(target)]);
                    if linker.classes.builtin(class) == Some(Builtin::Concurrent(MinimalHttpFuture))
                    {
                        code.extend(get(class, CANCEL_ORIGIN, 0));
                    } else {
                        code.push(W::LocalGet(0));
                    }
                    code.extend([set(target, CANCEL_ORIGIN), W::LocalGet(1)]);
                }
            }
            Op::Copy => {
                // The relay has no action. Reserve the empty callback slot.
                locals.extend([PAYLOAD, PAYLOAD]);
                stages::attach(RELAY, linker, &mut code)?;
            }
            Op::Timeout(value) => {
                deadlines::timeout(class, value, linker, &mut code);
                locals.push(ValType::I64);
            }
            Op::Delayed(explicit) => {
                deadlines::factory(class, explicit, linker, &mut code)?;
                locals.push(ValType::I64);
            }
            Op::ExecuteDelayed => deadlines::execute(class, linker, &mut code),
            Op::ResumeStage => code.extend([
                W::LocalGet(0),
                cast(class),
                W::Call(linker.import(Import::FutureResume)),
            ]),
            Op::ApplyRecovery => stage_defaults::apply(class, linker, &mut code)?,
            Op::SubmitStage(kind, explicit) if linker.classes.builtin(class) == Some(Builtin::Concurrent(Stage)) => {
                stage_defaults::recover(class, kind == RECOVER_COMPOSE, true, explicit, linker, &mut code)?;
            }
            Op::Stage(RECOVER_COMPOSE) if linker.classes.builtin(class) == Some(Builtin::Concurrent(Stage)) => {
                stage_defaults::recover(class, true, false, false, linker, &mut code)?;
            }
            Op::SubmitStage(kind, explicit) => {
                async_task::prepare(class, kind, explicit, linker, &mut code)?;
                if is_pair(kind) {
                    stages::pair(kind | ASYNC, linker, &mut code)?;
                    locals.extend([PAYLOAD, PAYLOAD]);
                } else {
                    stages::attach(kind | ASYNC, linker, &mut code)?;
                    locals.push(PAYLOAD);
                }
                if explicit {
                    // The executor argument slot is free after wrapping the callback.
                    locals.pop();
                }
            }
            Op::Pair(kind) => {
                stages::pair(kind, linker, &mut code)?;
                locals.extend([PAYLOAD, PAYLOAD]);
            }
            Op::Stage(kind) => {
                nonnull(1, linker, &mut code);
                stages::attach(kind, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Op::Complete(_) | Op::Cancel => self.complete(class, linker, &mut code),
            Op::Done | Op::Cancelled | Op::Exceptional => {
                poll(W::I64Const(0), linker, &mut code);
                code.extend(get(class, STATE, 0));
                match self.operation {
                    Op::Done => code.extend([W::I32Const(PENDING), W::I32Ne]),
                    Op::Cancelled => code.extend([W::I32Const(CANCELLED), W::I32Eq]),
                    _ => code.extend([W::I32Const(FAILURE), W::I32GeU]),
                }
            }
            Op::Get | Op::GetTimed | Op::Join | Op::GetNow => {
                let scratch = match self.operation {
                    Op::GetTimed => {
                        nonnull(2, linker, &mut code);
                        let unit = linker.classes.load_builtin(Builtin::Concurrent(TimeUnit));
                        code.extend([W::LocalGet(0), cast(class)]);
                        time_unit::to_nanos(unit, 2, 1, 3, &mut code);
                        // Negative Java timeouts are immediate. -1 on the ABI means wait forever.
                        code.extend([
                            W::LocalTee(3),
                            W::I64Const(0),
                            W::LocalGet(3),
                            W::I64Const(0),
                            W::I64GtS,
                            W::Select,
                            W::Call(drive(linker)),
                        ]);
                        locals.push(ValType::I64);
                        4
                    }
                    Op::GetNow => {
                        poll(W::I64Const(0), linker, &mut code);
                        2
                    }
                    _ => {
                        poll(W::I64Const(-1), linker, &mut code);
                        1
                    }
                };
                self.report(class, scratch, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }

    fn complete<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        let failure = matches!(self.operation, Op::Complete(true));
        let cancel = matches!(self.operation, Op::Cancel);
        if failure {
            nonnull(1, linker, code);
        }
        poll(W::I64Const(0), linker, code);
        code.extend(get(class, STATE, 0));
        code.extend([W::I32Const(PENDING), W::I32Ne, W::If(BlockType::Empty)]);
        if cancel {
            code.extend(get(class, STATE, 0));
            code.extend([W::I32Const(CANCELLED), W::I32Eq]);
        } else {
            code.push(W::I32Const(0));
        }
        code.extend([W::Return, W::End]);

        if cancel && linker.classes.target_release() >= 16 {
            code.extend([
                W::LocalGet(1),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(linker.future_support(stages::Support::CancelReading)),
                W::If(BlockType::Empty),
                W::I32Const(1),
                W::Return,
                W::End,
                W::End,
            ]);
        }
        let http = linker.classes.load_builtin(Builtin::Concurrent(HttpFuture));
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(http)),
            W::If(BlockType::Empty),
        ]);
        let interrupt = if cancel && linker.classes.target_release() >= 16 {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        };
        release_http(class, http, interrupt, linker, code);
        code.push(W::End);
        if linker.classes.target_release() >= 11 {
            let opening = linker.builtin_instance(Builtin::Http(http::Class::WebSocketFuture));
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(HeapType::Concrete(opening)),
                W::If(BlockType::Empty),
            ]);
            http::websocket::finish_opening(class, opening, cancel, linker, code);
            code.push(W::End);

            let send = linker.builtin_instance(Builtin::Http(http::Class::WebSocketSendFuture));
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(HeapType::Concrete(send)),
                W::If(BlockType::Empty),
            ]);
            http::websocket::release(send, linker, code);
            code.push(W::End);
        }
        code.extend([W::LocalGet(0), cast(class)]);
        if cancel {
            code.push(W::I32Const(CANCELLED));
        } else {
            completion_state(failure, 1, linker, code);
        }
        code.extend([set(class, STATE), W::LocalGet(0), cast(class)]);
        if cancel {
            code.push(W::StructNewDefault(
                linker.exception(Builtin::CancellationException),
            ));
        } else {
            code.push(W::LocalGet(1));
        }
        code.push(set(class, OUTCOME));
        let handled = linker
            .classes
            .load_builtin(Builtin::Concurrent(HandledHttpFuture));
        let publisher = linker
            .classes
            .load_builtin(Builtin::Http(http::Class::ResponsePublisher));
        let slot = abi::http_layout::HANDLED_PUBLISHER;
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(handled)),
            W::If(BlockType::Empty),
        ]);
        if cancel && linker.classes.target_release() >= 11 {
            let interrupt = if linker.classes.target_release() >= 16 {
                W::LocalGet(1)
            } else {
                W::I32Const(0)
            };
            code.extend([interrupt, W::If(BlockType::Empty)]);
            code.extend(get(handled, slot, 0));
            code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            code.extend(get(handled, slot, 0));
            code.extend([
                cast(publisher),
                W::StructGet {
                    struct_type_index: publisher,
                    field_index: 0,
                },
                W::Call(linker.import(Import::AbortHttpResponse)),
                W::End,
                W::Else,
            ]);
            // Before headers arrive, unlinking the only listener can make
            // the raw exchange collectible. Detach first so dropping its
            // HttpTask cannot interrupt a non-interrupting cancellation.
            code.extend(get(handled, CANCEL_ORIGIN, 0));
            code.extend([
                W::RefTestNonNull(HeapType::Concrete(http)),
                W::If(BlockType::Empty),
            ]);
            code.extend(get(handled, CANCEL_ORIGIN, 0));
            code.extend([
                cast(http),
                W::StructGet {
                    struct_type_index: http,
                    field_index: TASK,
                },
                W::I32Const(0),
                W::Call(linker.import(Import::ReleaseHttp)),
                W::End,
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(0),
            cast(handled),
            W::RefNull(NULL_REF),
            set(handled, slot),
            W::End,
        ]);
        if cancel {
            code.extend([
                W::LocalGet(1),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                cast(class),
                W::Call(linker.import(Import::FutureCancelSource)),
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::Call(linker.import(Import::FutureNotify)),
            W::I32Const(1),
        ]);
    }

    fn report<R: Read + Seek>(
        self,
        class: u32,
        scratch: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        code.extend(get(class, STATE, 0));
        code.extend([W::I32Const(PENDING), W::I32Eq, W::If(BlockType::Empty)]);
        if matches!(self.operation, Op::GetNow) {
            code.extend([W::LocalGet(1), W::Return]);
        } else {
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::TimeoutException),
            ));
        }
        code.push(W::End);
        code.extend(get(class, OUTCOME, 0));
        code.push(W::LocalSet(scratch));
        code.extend(get(class, STATE, 0));
        code.extend([
            W::I32Const(SUCCESS),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(scratch),
            W::Return,
            W::End,
        ]);
        code.extend(get(class, STATE, 0));
        code.extend([W::I32Const(CANCELLED), W::I32Eq, W::If(BlockType::Empty)]);
        if linker.classes.target_release() >= 25 {
            let operation = match self.operation {
                Op::Join => "join",
                Op::GetNow => "getNow",
                _ => "get",
            };
            code.extend(exceptions::new_throwable(
                linker.exception(Builtin::CancellationException),
                W::LocalGet(scratch),
                W::Call(super::concat::word(operation, linker)),
                true,
            ));
        } else {
            code.push(W::LocalGet(scratch));
        }
        code.extend([W::Throw(TAG), W::End]);

        let join = matches!(self.operation, Op::Join | Op::GetNow);
        let completion = linker.exception(Builtin::CompletionException);
        code.extend([
            W::LocalGet(scratch),
            W::RefTestNonNull(HeapType::Concrete(completion)),
            W::If(BlockType::Empty),
        ]);
        if join {
            code.extend([W::LocalGet(scratch), W::Throw(TAG)]);
        } else {
            let throwable = linker.classes.load_builtin(Builtin::Throwable);
            code.extend(get(throwable, CAUSE_FIELD, scratch));
            code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            code.extend(get(throwable, CAUSE_FIELD, scratch));
            code.extend([W::LocalSet(scratch), W::End]);
        }
        let wrap = if join { stages::Support::Wrap } else { stages::Support::WrapExecution };
        code.extend([
            W::End,
            W::LocalGet(scratch),
            W::Call(linker.future_support(wrap)),
            W::Throw(TAG),
        ]);
        Ok(())
    }
}

fn cancelled_request<R: Read + Seek>(
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let message = super::concat::word("Request cancelled", linker);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::IOException),
        W::RefNull(NULL_REF),
        W::Call(message),
        false,
    ));
    code.push(W::LocalSet(scratch));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::CancellationException),
        W::LocalGet(scratch),
        W::Call(message),
        true,
    ));
    code.push(W::LocalSet(scratch));
    let completion = linker.exception(Builtin::CompletionException);
    exceptions::wrap_cause(completion, scratch, linker, code)?;
    Ok(())
}

// A reading exchange fails synchronously on interruption, even when the
// application executor is holding its normal completion callbacks.
fn cancel_reading<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let future = linker
        .classes
        .load_builtin(Builtin::Concurrent(Completable));
    let raw = linker.classes.load_builtin(Builtin::Concurrent(HttpFuture));
    let handled = linker
        .classes
        .load_builtin(Builtin::Concurrent(HandledHttpFuture));
    let publisher = linker
        .classes
        .load_builtin(Builtin::Http(http::Class::ResponsePublisher));
    let slot = abi::http_layout::HANDLED_PUBLISHER;
    // newIncompleteFuture is not attached to the source.
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(handled)),
        W::I32Eqz,
    ]);
    code.extend(get(future, PRODUCER, 0));
    code.extend([W::RefIsNull, W::I32Eqz, W::I32And, W::If(BlockType::Empty)]);
    code.extend(get(future, CANCEL_ORIGIN, 0));
    code.extend([W::LocalSet(0), W::End]);
    // Before headers arrive the handler has no publisher to abort. Its
    // upstream HTTP future still owns the in-flight stream.
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(handled)),
        W::If(BlockType::Empty),
    ]);
    code.extend(get(handled, slot, 0));
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(get(handled, CANCEL_ORIGIN, 0));
    code.extend([W::LocalSet(0), W::End, W::End]);
    let skip = [W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End];
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(raw)),
        W::If(BlockType::Empty),
    ]);
    code.extend(get(raw, TASK, 0));
    code.extend([W::Call(linker.import(Import::HttpReceiving)), W::I32Eqz]);
    code.extend(skip.clone());
    release_http(future, raw, W::I32Const(1), linker, code);
    code.extend([
        W::Else,
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(handled)),
        W::I32Eqz,
    ]);
    code.extend(skip);
    code.extend(get(handled, slot, 0));
    code.extend([
        cast(publisher),
        W::StructGet {
            struct_type_index: publisher,
            field_index: 0,
        },
        W::Call(linker.import(Import::AbortHttpResponse)),
        W::LocalGet(0),
        cast(handled),
        W::RefNull(NULL_REF),
        set(handled, slot),
        W::End,
    ]);
    cancelled_request(1, linker, code)?;
    code.extend([
        W::LocalSet(1),
        W::LocalGet(0),
        cast(future),
        W::LocalGet(1),
        set(future, OUTCOME),
        W::LocalGet(0),
        cast(future),
        W::I32Const(FAILURE),
        set(future, STATE),
        W::LocalGet(0),
        cast(future),
        W::Call(linker.import(Import::FutureNotify)),
        W::I32Const(1),
    ]);
    Ok(())
}

pub(super) fn refresh<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(Signature, Body)> {
    const RESULT: u32 = 2;
    const STATUS: u32 = 3;
    const EXECUTOR: u32 = 4;
    let future = linker
        .classes
        .load_builtin(Builtin::Concurrent(Completable));
    let http = linker.classes.load_builtin(Builtin::Concurrent(HttpFuture));
    let request = linker
        .classes
        .load_builtin(Builtin::Http(http::Class::RequestImpl));
    let response = linker
        .classes
        .load_builtin(Builtin::Http(http::Class::ResponseImpl));
    let bytes = linker.classes.load("[B")?;
    let mut code = Vec::new();
    let mut locals = vec![PAYLOAD, ValType::I32, PAYLOAD];
    code.extend(get(future, STATE, 0));
    code.extend([
        W::I32Const(PENDING),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    if linker.classes.target_release() >= 11 {
        locals.extend(http::websocket::refresh(future, linker, &mut code)?);
    }
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(http)),
        W::If(BlockType::Empty),
    ]);
    code.extend(get(http, HTTP_EXECUTOR, 0));
    code.extend([
        W::LocalTee(EXECUTOR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    http_task(http, &mut code);
    code.extend([
        W::Call(linker.import(Import::HttpTaskAborted)),
        W::If(BlockType::Empty),
    ]);
    release_http(future, http, W::I32Const(1), linker, &mut code);
    code.extend([
        W::LocalGet(0),
        cast(future),
        W::I32Const(FAILURE),
        set(future, STATE),
        W::LocalGet(0),
        cast(future),
    ]);
    code.extend(http::lifecycle::failure("shutdownNow", linker));
    code.extend([
        set(future, OUTCOME),
        W::LocalGet(0),
        cast(future),
        W::Call(linker.import(Import::FutureNotify)),
        W::Return,
        W::End,
        W::End,
    ]);
    // A queued executor may own completion after the native transfer is consumed.
    code.extend(get(http, TASK, 0));
    code.extend([W::RefIsNull, W::If(BlockType::Empty), W::Return, W::End]);
    code.extend(get(http, TASK, 0));
    for (slot, kind) in [
        (REQUEST, request),
        (RESPONSE, response),
        (BYTE_ARRAY, bytes),
    ] {
        code.extend(get(http, slot, 0));
        code.push(cast(kind));
    }
    let wait = linker.import(Import::PollHttp);
    code.extend([
        W::LocalGet(1),
        W::Call(wait),
        W::LocalSet(RESULT),
        W::LocalTee(STATUS),
        W::I32Const(abi::HTTP_PENDING),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    unwatch_http(future, http, linker, &mut code);
    code.extend([
        W::LocalGet(EXECUTOR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend([W::LocalGet(0), cast(http)]);
    code.extend(get(http, TASK, 0));
    code.extend([set(http, DELIVERY), W::End]);
    clear_http(http, &mut code);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_BIND_FAILURE),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    http::inet_address::bind_failure(RESULT, false, linker, &mut code);
    code.extend([W::LocalSet(RESULT), W::End]);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_PROTOCOL_FAILURE),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(http::protocol_failure(RESULT, linker));
    code.extend([W::LocalSet(RESULT), W::End]);
    for status in http::EXCHANGE_FAILURES {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        http::exchange_failure(status, RESULT, linker, &mut code)?;
        code.extend([W::LocalSet(RESULT), W::End]);
    }
    code.extend([
        W::LocalGet(STATUS),
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(RESULT),
        W::Else,
    ]);
    for (status, exception) in [
        (
            abi::HTTP_TLS_FAILURE,
            Builtin::Crypto(crypto::Class::HandshakeException),
        ),
        (abi::HTTP_TIMEOUT, Builtin::Http(http::Class::Timeout)),
        (
            abi::HTTP_CONNECT_TIMEOUT,
            Builtin::Http(http::Class::ConnectTimeout),
        ),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        if status == abi::HTTP_TIMEOUT {
            code.extend(http::request_timeout(linker));
        } else if status == abi::HTTP_CONNECT_TIMEOUT {
            http::connect_timeout(linker, &mut code, false);
        } else {
            code.push(W::StructNewDefault(linker.exception(exception)));
        }
        code.push(W::Else);
    }
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_UPLOAD_FAILURE),
        W::I32Eq,
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_TLS_CALLBACK_FAILURE),
        W::I32Eq,
        W::I32Or,
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_COOKIE_CALLBACK_FAILURE),
        W::I32Eq,
        W::I32Or,
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_BIND_FAILURE),
        W::I32Eq,
        W::I32Or,
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_PROTOCOL_FAILURE),
        W::I32Eq,
        W::I32Or,
    ]);
    for status in http::EXCHANGE_FAILURES {
        code.extend([W::LocalGet(STATUS), W::I32Const(status), W::I32Eq, W::I32Or]);
    }
    code.push(W::If(BlockType::Result(PAYLOAD)));
    code.extend([W::LocalGet(RESULT), W::Else]);
    for (status, message) in [
        (abi::HTTP_CLIENT_CLOSED, "closed"),
        (abi::HTTP_CLIENT_ABORTED, "shutdownNow"),
        (abi::HTTP_RETRY_LIMIT, "Too many retries"),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.extend(http::lifecycle::failure(message, linker));
        code.push(W::Else);
    }
    code.extend([
        W::StructNewDefault(linker.exception(Builtin::IOException)),
        W::End,
        W::End,
        W::End,
        W::End,
        W::End,
        W::End,
        W::End,
        W::End,
        W::LocalSet(RESULT),
    ]);
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(abi::HTTP_REQUEST_CANCELLED),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    cancelled_request(RESULT, linker, &mut code)?;
    code.extend([W::LocalSet(RESULT), W::End]);
    code.extend([
        W::LocalGet(EXECUTOR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    http::executor::deliver(EXECUTOR, RESULT, STATUS, linker, &mut code)?;
    code.extend([
        W::End,
        W::LocalGet(0),
        cast(future),
        W::I32Const(SUCCESS),
        W::I32Const(FAILURE),
        W::LocalGet(STATUS),
        W::I32Eqz,
        W::Select,
        set(future, STATE),
        W::LocalGet(0),
        cast(future),
        W::LocalGet(RESULT),
        set(future, OUTCOME),
        W::LocalGet(0),
        cast(future),
        W::Call(linker.import(Import::FutureNotify)),
        W::Else,
    ]);
    code.extend([
        W::RefNull(EXTERN_HEAP),
        W::RefNull(HeapType::Concrete(request)),
        W::RefNull(HeapType::Concrete(response)),
        W::RefNull(HeapType::Concrete(bytes)),
        W::LocalGet(1),
        W::Call(wait),
        W::Drop,
        W::Drop,
        W::End,
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(future), Value::Long],
            result: None,
        },
        Body::new(locals, code),
    ))
}

fn poll<R: Read + Seek>(wait: W<'static>, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let future = linker
        .classes
        .load_builtin(Builtin::Concurrent(Completable));
    code.extend([W::LocalGet(0), cast(future), wait, W::Call(drive(linker))]);
}

pub(super) fn drive<R: Read + Seek>(linker: &mut Linker<R>) -> u32 {
    linker.future_refresh();
    linker.future_support(stages::Support::Watch);
    linker.future_support(stages::Support::HttpExecutor);
    linker.future_support(stages::Support::Wait)
}

pub(super) fn empty_links(code: &mut Vec<W<'static>>) {
    code.extend((0..3).map(|_| W::RefNull(NULL_REF)));
}

fn initial_state<R: Read + Seek>(
    failure: bool,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if failure {
        nonnull(local, linker, code);
    }
    completion_state(failure, local, linker, code);
}

fn completion_state<R: Read + Seek>(
    failure: bool,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if failure {
        let cancelled = linker.classes.load_builtin(Builtin::CancellationException);
        code.extend([
            W::I32Const(CANCELLED),
            W::I32Const(FAILURE),
            W::LocalGet(local),
            W::RefTestNonNull(HeapType::Concrete(cancelled)),
            W::Select,
        ]);
    } else {
        code.push(W::I32Const(SUCCESS));
    }
}

fn clear_http(class: u32, code: &mut Vec<W<'static>>) {
    for (field, heap) in [
        (TASK, EXTERN_HEAP),
        (REQUEST, NULL_REF),
        (RESPONSE, NULL_REF),
        (BYTE_ARRAY, NULL_REF),
    ] {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::RefNull(heap),
            set(class, field),
        ]);
    }
}

fn http_task(class: u32, code: &mut Vec<W<'static>>) {
    code.extend(get(class, TASK, 0));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
    ]);
    code.extend(get(class, DELIVERY, 0));
    code.push(W::Else);
    code.extend(get(class, TASK, 0));
    code.push(W::End);
}

fn release_http<R: Read + Seek>(
    future: u32,
    http: u32,
    interrupt: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    unwatch_http(future, http, linker, code);
    http_task(http, code);
    code.extend([interrupt, W::Call(linker.import(Import::ReleaseHttp))]);
    clear_http(http, code);
    for (slot, heap) in [(HTTP_EXECUTOR, NULL_REF), (DELIVERY, EXTERN_HEAP)] {
        code.extend([
            W::LocalGet(0),
            cast(http),
            W::RefNull(heap),
            set(http, slot),
        ]);
    }
}

fn unwatch_http<R: Read + Seek>(
    future: u32,
    http: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(0), cast(future)]);
    code.extend(get(http, TASK, 0));
    code.extend([W::I32Const(0), W::Call(linker.import(Import::FutureWatch))]);
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn get(class: u32, field_index: u32, local: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(local),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index,
        },
    ]
}

fn set(class: u32, field_index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index,
    }
}

fn nonnull<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::LocalGet(local));
    exceptions::check_nonnull(code, local, linker.exception(Builtin::NullPointerException));
    code.push(W::Drop);
}
