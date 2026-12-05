use std::{cell::RefCell, ops::Range, sync::Arc};

/// The active tail starts small and grows geometrically; sealing shrinks it.
const TAIL_INITIAL_CAPACITY: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Coordinate {
    Integer(i64),
    Time { ticks: u64, frequency: u64 },
    Scalar(f64),
}

impl Coordinate {
    pub fn value(self) -> f64 {
        match self {
            Self::Integer(value) => value as f64,
            Self::Time { ticks, frequency } => ticks as f64 * 1000.0 / frequency as f64,
            Self::Scalar(value) => value,
        }
    }

    /// Subtract integers/ticks before conversion, including above 2^53.
    pub fn relative_to(self, origin: Self) -> f64 {
        match (self, origin) {
            (Self::Integer(value), Self::Integer(base)) => (value as i128 - base as i128) as f64,
            (
                Self::Time { ticks, frequency },
                Self::Time {
                    ticks: base,
                    frequency: base_frequency,
                },
            ) if frequency == base_frequency => {
                (ticks as i128 - base as i128) as f64 * 1000.0 / frequency as f64
            }
            _ => self.value() - origin.value(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: Coordinate,
    pub y: Coordinate,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub source_index: usize,
    pub segment_id: u32,
    pub point: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeometryBlock {
    pub id: usize,
    pub content_version: u64,
    pub source_range: Range<usize>,
    pub origin: Point,
    /// A connector belongs to this block, not to the preceding block.
    pub connector: Option<Sample>,
    pub samples: Vec<Sample>,
    pub relative_points: Vec<[f64; 2]>,
    /// Bounds in local coordinates include the connector.
    pub bounds: [f64; 4],
}

impl GeometryBlock {
    fn new(id: usize, version: u64, samples: Vec<Sample>, previous: Option<Sample>) -> Self {
        let first = samples[0];
        let connector = previous.filter(|p| p.segment_id == first.segment_id);
        let origin = first.point;
        let relative_points: Vec<_> = samples
            .iter()
            .map(|s| {
                [
                    s.point.x.relative_to(origin.x),
                    s.point.y.relative_to(origin.y),
                ]
            })
            .collect();
        let mut bounds = [0.0_f64; 4];
        for p in relative_points.iter().copied().chain(connector.map(|s| {
            [
                s.point.x.relative_to(origin.x),
                s.point.y.relative_to(origin.y),
            ]
        })) {
            bounds[0] = bounds[0].min(p[0]);
            bounds[1] = bounds[1].max(p[0]);
            bounds[2] = bounds[2].min(p[1]);
            bounds[3] = bounds[3].max(p[1]);
        }
        Self {
            id,
            content_version: version,
            source_range: first.source_index..samples.last().unwrap().source_index + 1,
            origin,
            connector,
            samples,
            relative_points,
            bounds,
        }
    }

    fn start(
        id: usize,
        version: u64,
        sample: Sample,
        connector: Option<Sample>,
        capacity: usize,
    ) -> Self {
        let origin = sample.point;
        let mut bounds = [0.0_f64; 4];
        if let Some(connector) = connector {
            extend_bounds(
                &mut bounds,
                [
                    connector.point.x.relative_to(origin.x),
                    connector.point.y.relative_to(origin.y),
                ],
            );
        }
        let mut samples = Vec::with_capacity(capacity.max(1));
        let mut relative_points = Vec::with_capacity(capacity.max(1));
        samples.push(sample);
        relative_points.push([0.0, 0.0]);
        Self {
            id,
            content_version: version,
            source_range: sample.source_index..sample.source_index + 1,
            origin,
            connector,
            samples,
            relative_points,
            bounds,
        }
    }

    /// Appends to the active tail; existing relative points are never recomputed.
    fn push(&mut self, sample: Sample, version: u64) {
        let relative = [
            sample.point.x.relative_to(self.origin.x),
            sample.point.y.relative_to(self.origin.y),
        ];
        self.samples.push(sample);
        self.relative_points.push(relative);
        extend_bounds(&mut self.bounds, relative);
        self.source_range.end = sample.source_index + 1;
        self.content_version = version;
    }

    /// Keeps the samples before `from`; an emptied tail is dropped by the store.
    fn truncate_to(&mut self, from: usize, version: u64) {
        let split = self
            .samples
            .partition_point(|sample| sample.source_index < from);
        self.samples.truncate(split);
        self.relative_points.truncate(split);
        self.content_version = version;
        if let Some(last) = self.samples.last() {
            self.source_range.end = last.source_index + 1;
        }
        self.recompute_bounds();
    }

    fn recompute_bounds(&mut self) {
        let mut bounds = [0.0_f64; 4];
        for point in self.relative_points.iter().copied() {
            extend_bounds(&mut bounds, point);
        }
        if let Some(connector) = self.connector {
            extend_bounds(
                &mut bounds,
                [
                    connector.point.x.relative_to(self.origin.x),
                    connector.point.y.relative_to(self.origin.y),
                ],
            );
        }
        self.bounds = bounds;
    }

    /// Breaks do not become line segments. Repeated/zero-length points remain.
    pub fn segments(&self) -> impl Iterator<Item = (Sample, Sample)> + '_ {
        self.connector
            .map(|p| (p, self.samples[0]))
            .into_iter()
            .chain(self.samples.windows(2).map(|w| (w[0], w[1])))
            .filter(|(a, b)| a.segment_id == b.segment_id)
    }
}

fn extend_bounds(bounds: &mut [f64; 4], point: [f64; 2]) {
    bounds[0] = bounds[0].min(point[0]);
    bounds[1] = bounds[1].max(point[0]);
    bounds[2] = bounds[2].min(point[1]);
    bounds[3] = bounds[3].max(point[1]);
}

/// Sealed blocks first, then the mutable active tail. Ids are contiguous.
pub struct GeometryBlocks<'a> {
    sealed: std::slice::Iter<'a, Arc<GeometryBlock>>,
    tail: Option<&'a GeometryBlock>,
}

impl<'a> Iterator for GeometryBlocks<'a> {
    type Item = &'a GeometryBlock;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(block) = self.sealed.next() {
            Some(block)
        } else {
            self.tail.take()
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}

impl ExactSizeIterator for GeometryBlocks<'_> {
    fn len(&self) -> usize {
        self.sealed.len() + usize::from(self.tail.is_some())
    }
}

#[derive(Clone, Debug)]
pub struct GeometryStore {
    capacity: usize,
    sealed: Vec<Arc<GeometryBlock>>,
    tail: Option<GeometryBlock>,
    /// Published identity for the mutable tail; reused while its content is unchanged.
    tail_snapshot: RefCell<Option<Arc<GeometryBlock>>>,
}

impl GeometryStore {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0);
        Self {
            capacity,
            sealed: Vec::new(),
            tail: None,
            tail_snapshot: RefCell::new(None),
        }
    }

    /// Sealed blocks followed by the active tail, in source order.
    pub fn blocks(&self) -> GeometryBlocks<'_> {
        GeometryBlocks {
            sealed: self.sealed.iter(),
            tail: self.tail.as_ref(),
        }
    }

    /// Blocks that already have a stable `Arc` identity, in source order.
    pub fn sealed_blocks(&self) -> &[Arc<GeometryBlock>] {
        &self.sealed
    }

    /// Owned snapshot for callers that keep blocks beyond a borrow. Only the
    /// active tail is copied; sealed blocks stay shared.
    pub fn owned_blocks(&self) -> Vec<Arc<GeometryBlock>> {
        let mut blocks = self.sealed.clone();
        if let Some(tail) = &self.tail {
            let mut snapshot = self.tail_snapshot.borrow_mut();
            let current = snapshot.as_ref().is_some_and(|cached| {
                cached.content_version == tail.content_version
                    && cached.source_range == tail.source_range
                    && cached.samples.len() == tail.samples.len()
            });
            if !current {
                *snapshot = Some(Arc::new(tail.clone()));
            }
            blocks.push(Arc::clone(snapshot.as_ref().unwrap()));
        }
        blocks
    }

    pub fn samples(&self) -> impl Iterator<Item = Sample> + '_ {
        self.blocks()
            .flat_map(|block| block.samples.iter().copied())
    }

    fn block_count(&self) -> usize {
        self.sealed.len() + usize::from(self.tail.is_some())
    }

    fn last_sample(&self) -> Option<Sample> {
        self.tail
            .as_ref()
            .and_then(|tail| tail.samples.last().copied())
            .or_else(|| {
                self.sealed
                    .last()
                    .and_then(|block| block.samples.last().copied())
            })
    }

    /// Seals the active tail. Called once a prefix can no longer change.
    pub(crate) fn seal(&mut self) {
        self.tail_snapshot.get_mut().take();
        if let Some(mut tail) = self.tail.take() {
            tail.samples.shrink_to_fit();
            tail.relative_points.shrink_to_fit();
            self.sealed.push(Arc::new(tail));
        }
    }

    fn start_tail(&mut self, sample: Sample, version: u64) {
        let connector = self
            .last_sample()
            .filter(|previous| previous.segment_id == sample.segment_id);
        let capacity = self.capacity.min(TAIL_INITIAL_CAPACITY);
        self.tail = Some(GeometryBlock::start(
            self.sealed.len(),
            version,
            sample,
            connector,
            capacity,
        ));
    }

    fn append_samples(&mut self, samples: impl Iterator<Item = Sample>, version: u64) -> usize {
        let mut written = 0;
        for sample in samples {
            written += 1;
            let full = self
                .tail
                .as_ref()
                .is_some_and(|tail| tail.samples.len() == self.capacity);
            let split = self
                .tail
                .as_ref()
                .and_then(|tail| tail.samples.last())
                .is_some_and(|last| last.segment_id != sample.segment_id);
            if full || split {
                self.seal();
            }
            match &mut self.tail {
                Some(tail) => tail.push(sample, version),
                None => self.start_tail(sample, version),
            }
        }
        written
    }

    fn rebuild_from(
        &mut self,
        first: usize,
        from: usize,
        replacement: impl Iterator<Item = Sample>,
        version: u64,
    ) -> GeometryWrite {
        self.tail = None;
        let head: Vec<Sample> = self.sealed[first]
            .samples
            .iter()
            .copied()
            .take_while(|sample| sample.source_index < from)
            .collect();
        self.sealed.truncate(first);
        let mut written = head.len();
        if !head.is_empty() {
            let previous = self
                .sealed
                .last()
                .and_then(|block| block.samples.last())
                .copied();
            self.tail = Some(GeometryBlock::new(first, version, head, previous));
        }
        written += self.append_samples(replacement, version);
        GeometryWrite {
            blocks: first..self.block_count(),
            samples: written,
        }
    }

    pub(crate) fn replace_from(
        &mut self,
        from: usize,
        replacement: impl Iterator<Item = Sample>,
        version: u64,
    ) -> GeometryWrite {
        let first = self
            .sealed
            .partition_point(|block| block.source_range.end <= from);
        if first < self.sealed.len() {
            // History rewrote a sealed block: rebuild only the affected suffix.
            return self.rebuild_from(first, from, replacement, version);
        }
        let tail_first = self.sealed.len();
        if let Some(tail) = &mut self.tail
            && tail.source_range.end > from
        {
            tail.truncate_to(from, version);
            if tail.samples.is_empty() {
                self.tail = None;
            }
        }
        let written = self.append_samples(replacement, version);
        GeometryWrite {
            blocks: tail_first..self.block_count(),
            samples: written,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GeometryWrite {
    /// Block ids whose content was created or rewritten.
    pub blocks: Range<usize>,
    /// Samples actually written, not the whole rebuilt block payload.
    pub samples: usize,
}
