//! An example of using white noise

extern crate noise;

use noise::{
    core::white::{white_2d, white_3d, white_4d},
    permutationtable::PermutationTable,
    utils::*,
};

mod utils;

fn main() {
    let hasher = PermutationTable::new(0);
    utils::write_example_to_file(
        &PlaneMapBuilder::new_fn(|point| white_2d(point.into(), &hasher) * 2.0 - 1.0)
            .set_size(1024, 1024)
            .set_x_bounds(-5.0, 5.0)
            .set_y_bounds(-5.0, 5.0)
            .build(),
        "white 2d.png",
    );

    utils::write_example_to_file(
        &PlaneMapBuilder::new_fn(|point| white_3d(point.into(), &hasher) * 2.0 - 1.0)
            .set_size(1024, 1024)
            .set_x_bounds(-5.0, 5.0)
            .set_y_bounds(-5.0, 5.0)
            .build(),
        "white 3d.png",
    );

    utils::write_example_to_file(
        &PlaneMapBuilder::new_fn(|point| white_4d(point.into(), &hasher) * 2.0 - 1.0)
            .set_size(1024, 1024)
            .set_x_bounds(-5.0, 5.0)
            .set_y_bounds(-5.0, 5.0)
            .build(),
        "white 4d.png",
    );
}
