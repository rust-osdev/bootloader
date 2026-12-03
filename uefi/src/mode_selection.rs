//! Resolution selection for the UEFI Graphics Output Protocol.

/// Selects a framebuffer resolution based on the configured constraints.
///
/// Minimum and maximum dimensions are hard requirements.
/// Preferred resolutions are checked in the order provided.
/// If none of the preferred resolutions are available, the largest
/// available resolution satisfying the constraints is selected.
pub(crate) fn select_framebuffer_resolution<I, F, P>(
    mut resolutions: F,
    minimum_width: Option<usize>,
    minimum_height: Option<usize>,
    maximum_width: Option<usize>,
    maximum_height: Option<usize>,
    preferred_resolutions: P,
) -> Option<(usize, usize)>
where
    I: IntoIterator<Item = (usize, usize)>,
    F: FnMut() -> I,
    P: IntoIterator<Item = (usize, usize)>,
{
    let is_valid = |(width, height): &(usize, usize)| {
        minimum_width.map_or(true, |minimum| *width >= minimum)
            && minimum_height.map_or(true, |minimum| *height >= minimum)
            && maximum_width.map_or(true, |maximum| *width <= maximum)
            && maximum_height.map_or(true, |maximum| *height <= maximum)
    };

    for preferred in preferred_resolutions {
        if resolutions()
            .into_iter()
            .any(|mode| mode == preferred && is_valid(&mode))
        {
            return Some(preferred);
        }
    }

    resolutions()
        .into_iter()
        .filter(is_valid)
        .max_by_key(|(width, height)| ((*width as u128) * (*height as u128), *width, *height))
}

#[cfg(test)]
mod tests {
    use super::select_framebuffer_resolution;

    #[test]
    fn selects_first_available_preferred_resolution() {
        let modes = [(1280, 800), (1920, 1080), (2560, 1440)];
        let preferred = [(1920, 1080), (1280, 800)];

        assert_eq!(
            select_framebuffer_resolution(
                || modes,
                None,
                None,
                None,
                None,
                preferred.iter().copied()
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn skips_unavailable_preferred_resolutions() {
        let modes = [(1280, 800), (1920, 1080)];
        let preferred = [(2560, 1440), (1920, 1080)];

        assert_eq!(
            select_framebuffer_resolution(
                || modes,
                None,
                None,
                None,
                None,
                preferred.iter().copied()
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn enforces_minimum_dimensions() {
        let modes = [(1280, 800), (1920, 1080), (2560, 1440)];

        assert_eq!(
            select_framebuffer_resolution(|| modes, Some(1920), Some(1080), None, None, []),
            Some((2560, 1440))
        );
    }

    #[test]
    fn enforces_maximum_dimensions() {
        let modes = [(1280, 800), (1920, 1080), (2560, 1440)];

        assert_eq!(
            select_framebuffer_resolution(|| modes, None, None, Some(1920), Some(1080), []),
            Some((1920, 1080))
        );
    }

    #[test]
    fn falls_back_to_largest_valid_resolution() {
        let modes = [(800, 600), (1280, 800), (1920, 1080)];
        let preferred = [(2560, 1440)];

        assert_eq!(
            select_framebuffer_resolution(
                || modes,
                None,
                None,
                None,
                None,
                preferred.iter().copied()
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn returns_none_when_no_resolution_satisfies_constraints() {
        let modes = [(1280, 800), (1920, 1080)];

        assert_eq!(
            select_framebuffer_resolution(|| modes, Some(2560), None, None, None, []),
            None
        );
    }

    #[test]
    fn skips_preferred_resolution_that_violates_constraints() {
        let modes = [(1280, 800), (1920, 1080), (2560, 1440)];
        let preferred = [(1280, 800), (1920, 1080)];

        assert_eq!(
            select_framebuffer_resolution(
                || modes,
                Some(1920),
                Some(1080),
                None,
                None,
                preferred.iter().copied(),
            ),
            Some((1920, 1080))
        );
    }

    #[test]
    fn uses_deterministic_tiebreaker_for_equal_area_resolutions() {
        let modes = [(1600, 900), (1200, 1200)];

        assert_eq!(
            select_framebuffer_resolution(|| modes, None, None, None, None, []),
            Some((1600, 900))
        );
    }
}
