use polars::prelude::*;
use pyo3::prelude::*;
use std::fs::File;
use std::io::Cursor;

// Structure for a feed and all its tables
#[pyclass]
pub struct Feed {
    units: String,
    agency: Option<DataFrame>,
    stops: Option<DataFrame>,
    routes: Option<DataFrame>,
    trips: Option<DataFrame>,
    stop_times: Option<DataFrame>,
    calendar: Option<DataFrame>,
    calendar_dates: Option<DataFrame>,
}

#[pymethods]
impl Feed {
    #[new]
    pub fn new() -> Self {
        Feed {
            units: "m".to_string(),
            agency: None,
            stops: None,
            routes: None,
            trips: None,
            stop_times: None,
            calendar: None,
            calendar_dates: None,
        }
    }

    // Load a GTFS feed from a ZIP file
    pub fn from_zip_file(&mut self, zip_path: &str) -> PyResult<()> {
        let file = File::open(zip_path)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(
                format!("Failed to open ZIP: {}", e)
            ))?;

        let mut archive = ::zip::ZipArchive::new(file)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(
                format!("Failed to read ZIP: {}", e)
            ))?;

        // Helper function to read a CSV file from the ZIP
        let read_csv_from_zip = |archive: &mut ::zip::ZipArchive<File>, filename: &str| -> Result<DataFrame, String> {
            let mut file = archive.by_name(filename)
                .map_err(|e| format!("File '{}' not found: {}", filename, e))?;

            let mut contents = Vec::new();
            std::io::copy(&mut file, &mut contents)
                .map_err(|e| format!("Failed to read file: {}", e))?;

            let cursor = Cursor::new(contents);

            CsvReadOptions::default()
                .with_has_header(true)
                .into_reader_with_file_handle(cursor)
                .finish()
                .map_err(|e| format!("Failed to parse CSV: {}", e))
        };

        // Load required files
        self.agency = read_csv_from_zip(&mut archive, "agency.txt").ok();
        self.stops = read_csv_from_zip(&mut archive, "stops.txt").ok();
        self.routes = read_csv_from_zip(&mut archive, "routes.txt").ok();
        self.trips = read_csv_from_zip(&mut archive, "trips.txt").ok();
        self.stop_times = read_csv_from_zip(&mut archive, "stop_times.txt").ok();

        // Load optional files
        self.calendar = read_csv_from_zip(&mut archive, "calendar.txt").ok();
        self.calendar_dates = read_csv_from_zip(&mut archive, "calendar_dates.txt").ok();

        Ok(())
    }

    // Get the shape (rows, cols) of a dataframe
    pub fn agency_shape(&self) -> Option<(usize, usize)> {
        self.agency.as_ref().map(|df| df.shape())
    }

    pub fn stops_shape(&self) -> Option<(usize, usize)> {
        self.stops.as_ref().map(|df| df.shape())
    }

    pub fn routes_shape(&self) -> Option<(usize, usize)> {
        self.routes.as_ref().map(|df| df.shape())
    }

    // Get column names
    pub fn agency_columns(&self) -> Option<Vec<String>> {
        self.agency.as_ref().map(|df| {
            df.get_column_names().iter().map(|s| s.to_string()).collect()
        })
    }

    pub fn stops_columns(&self) -> Option<Vec<String>> {
        self.stops.as_ref().map(|df| {
            df.get_column_names().iter().map(|s| s.to_string()).collect()
        })
    }
}
