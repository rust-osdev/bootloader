//! Resolution selection for the UEFI Graphics Output Protocol.

const DEFAULT_PREFERRED_WIDTH: usize = 1280;
const DEFAULT_PREFERRED_HEIGHT: usize = 800;

/// Selects the available resolution that best matches the configured constraints.
///
/// Minimum dimensions are hard lower bounds when a matching mode exists. Maximum
/// dimensions are hard upper bounds. If no mode satisfies the minimums, the
/// highest-resolution mode within the maximum dimensions is used as a fallback.
pub(crate) fn select_framebuffer_resolution(
    resolutions: impl IntoIterator<Item = (usize, usize)>,
    minimum_width: Option<usize>,
    minimum_height: Option<usize>,
    maximum_width: Option<usize>,
    maximum_height: Option<usize>,
    preferred_width: Option<usize>,
    preferred_height: Option<usize>,
) -> Option<(usize, usize)> {
    let target_width = preferred_width
        .or(minimum_width)
        .unwrap_or(DEFAULT_PREFERRED_WIDTH);
    let target_height = preferred_height
        .or(minimum_height)
        .unwrap_or(DEFAULT_PREFERRED_HEIGHT);

    let mut best_fit: Option<((u128, u128, usize, usize), (usize, usize))> = None;
    let mut fallback: Option<((u128, usize, usize), (usize, usize))> = None;

    for (width, height) in resolutions {
        if maximum_width.is_some_and(|maximum| width > maximum)
            || maximum_height.is_some_and(|maximum| height > maximum)
        {
            continue;
        }

        let area = (width as u128) * (height as u128);
        let fallback_key = (area, width, height);
        if fallback
            .as_ref()
            .map_or(true, |(best_key, _)| fallback_key > *best_key)
        {
            fallback = Some((fallback_key, (width, height)));
        }

        let meets_minimums = minimum_width.map_or(true, |minimum| width >= minimum)
            && minimum_height.map_or(true, |minimum| height >= minimum);
        if !meets_minimums {
            continue;
        }

        let width_delta = width.abs_diff(target_width) as u128;
        let height_delta = height.abs_diff(target_height) as u128;
        let distance = width_delta * width_delta + height_delta * height_delta;
        let score = (distance, area, width, height);
        if best_fit
            .as_ref()
            .map_or(true, |(best_score, _)| score < *best_score)
        {
            best_fit = Some((score, (width, height)));
        }
    }

    best_fit
        .map(|(_, resolution)| resolution)
        .or_else(|| fallback.map(|(_, resolution)| resolution))
}

#[cfg(test)]
mod tests {
    use super::select_framebuffer_resolution;

    #[test]
    fn defaults_to_a_reasonable_resolution_instead_of_firmware_order() {
        let modes = [(800, 600), (3840, 2160), (1280, 800), (1920, 1080)];

        assert_eq!(
            select_framebuffer_resolution(modes, None, None, None, None, None, None),
            Some((1280, 800))
        );
    }

    #[test]
    fn prefers_the_closest_mode_that_meets_minimum_dimensions() {
        let modes = [(2560, 1600), (1920, 1200), (1920, 1080), (3840, 2160)];

        assert_eq!(
            select_framebuffer_resolution(
                modes,
                Some(1920),
                Some(1080),
                None,
                None,
                None,
                None
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn preferred_dimensions_are_used_as_the_target() {
        let modes = [(1280, 800), (1920, 1080), (2560, 1440)];

        assert_eq!(
            select_framebuffer_resolution(
                modes,
                None,
                None,
                None,
                None,
                Some(1920),
                Some(1080)
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn maximum_dimensions_are_never_exceeded() {
        let modes = [(1280, 800), (1920, 1080), (2560, 1600)];

        assert_eq!(
            select_framebuffer_resolution(
                modes,
                None,
                None,
                Some(1920),
                Some(1080),
                Some(1920),
                Some(1080)
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn falls_back_to_the_largest_mode_within_maximum_dimensions() {
        let modes = [(800, 600), (1280, 800), (1920, 1080), (2560, 1440)];

        assert_eq!(
            select_framebuffer_resolution(
                modes,
                Some(3840),
                Some(2160),
                Some(1920),
                Some(1080),
                None,
                None
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn returns_none_when_no_mode_satisfies_maximum_dimensions() {
        let modes = [(1920, 1080), (2560, 1440)];

        assert_eq!(
            select_framebuffer_resolution(
                modes,
                None,
                None,
                Some(1280),
                Some(800),
                None,
                None
            ),
            None
        );
    }
}
