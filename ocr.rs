/*
 * OCR Module for Image-to-Text Conversion
 * ----------------------------------------
 * Functionality:
 * - Extract text from an image using Tesseract OCR
 * - Parse scanned text to retrieve book title and author
 *
 * Dependencies:
 * - tesseract_sys  for OCR processing
 * - leptonica_sys  for image handling
 */

use std::ffi::CString;
use tesseract_sys::*;
use leptonica_sys::pixRead;

pub struct OCR;

impl OCR {
    /*
     * Function: scan_image
     * --------------------
     * Uses Tesseract OCR to extract text from the given image file
     *
     * Parameters:
     * - image_path     Path to the image file
     *
     * Returns:
     * - Ok(String)     Extracted text on success
     * - Err(String)    Error if OCR processing fails
     */
    
    pub fn scan_image(image_path: &str) -> Result<String, String> {
        let tess = unsafe { TessBaseAPICreate() };
        let c_path = CString::new(image_path).map_err(|_| "Invalid image path".to_string())?;
        let c_lang = CString::new("eng").unwrap();

        unsafe {
            if TessBaseAPIInit3(tess, std::ptr::null(), c_lang.as_ptr()) != 0 {
                TessBaseAPIDelete(tess);
                return Err("Could not initialize tesseract".to_string());
            }

            TessBaseAPISetPageSegMode(tess, 6);

            TessBaseAPISetVariable(
                tess,
                CString::new("tessedit_char_whitelist").unwrap().as_ptr(),
                CString::new("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,!?:;").unwrap().as_ptr(),
            );

            // LOAD
            let pix = pixRead(c_path.as_ptr());
            if pix.is_null() {
                return Err("Failed to read image".to_string());
            }
    
            // IMAGE -> TESS
            TessBaseAPISetImage2(tess, pix);
    
            // OCR
            TessBaseAPIRecognize(tess, std::ptr::null_mut());
            let text = TessBaseAPIGetUTF8Text(tess);
            if text.is_null() {
                return Err("Could not get text".to_string());
            }
    
            let result = CString::from_raw(text).into_string().unwrap();
            TessBaseAPIDelete(tess);
            Ok(result)
        }
    }

    /*
     * Function: parse_scanned_text
     * -----------------------------
     * Extracts the book title and author from the scanned text.
     *
     * Parameters:
     * - text                Scanned text from an image.
     *
     * Returns:
     * - (String, String)    Tuple containing the book's title and author.
     */

    pub fn parse_scanned_text(text: &str) -> (String, String) {
        let lines: Vec<&str> = text.lines().collect();

        let title = match (lines.get(0), lines.get(1)) {
            (Some(&first), Some(&second)) => format!("{} {}", first, second),
            (Some(&first), None) => first.to_string(),
            _ => "Unknown Title".to_string(),
        };

        let author = lines.get(2).map(|&a| a.to_string()).unwrap_or("Unknown Author".to_string());
        (title, author)
    }
}
