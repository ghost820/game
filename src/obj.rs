use crate::math::Vec3;
use crate::memory::MemoryArena;
use crate::model::Model;

#[derive(Debug)]
pub enum ObjError {
    NonTriangularFace { line: usize },
    InvalidVertex { line: usize },
    InvalidFaceIndex { line: usize },
}

pub fn load_obj<'a>(source: &str, arena: &'a MemoryArena) -> Result<Model<'a>, ObjError> {
    let (vertex_count, face_count) = count_elements(source)?;

    let vertices = arena.push_array(vertex_count, Vec3::ZERO);
    let faces = arena.push_array(face_count, [0; 3]);

    let mut vertex_index = 0;
    let mut face_index = 0;

    for (index, line) in source.lines().enumerate() {
        let mut fields = line_fields(line);

        match fields.next() {
            Some("v") => {
                vertices[vertex_index] = parse_vertex(fields, index + 1)?;
                vertex_index += 1;
            }
            Some("f") => {
                faces[face_index] = parse_face(fields, vertex_index, index + 1)?;
                face_index += 1;
            }
            _ => {}
        }
    }

    Ok(Model { vertices, faces })
}

fn line_fields(line: &str) -> impl Iterator<Item = &str> {
    let line = line.split_once('#').map_or(line, |(content, _)| content);

    line.split_ascii_whitespace()
}

fn count_elements(source: &str) -> Result<(usize, usize), ObjError> {
    let mut vertex_count = 0;
    let mut face_count = 0;

    for (index, line) in source.lines().enumerate() {
        let mut fields = line_fields(line);

        match fields.next() {
            Some("v") => {
                parse_vertex(fields, index + 1)?;
                vertex_count += 1;
            }
            Some("f") => {
                parse_face(fields, vertex_count, index + 1)?;
                face_count += 1;
            }
            _ => {}
        }
    }

    Ok((vertex_count, face_count))
}

fn parse_vertex<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<Vec3, ObjError> {
    let mut coordinate = || {
        fields
            .next()
            .and_then(|field| field.parse::<f32>().ok())
            .filter(|value| value.is_finite())
            .ok_or(ObjError::InvalidVertex { line })
    };

    let x = coordinate()?;
    let y = coordinate()?;
    let z = coordinate()?;

    if fields.next().is_some() {
        return Err(ObjError::InvalidVertex { line });
    }

    Ok(Vec3::new(x, y, z))
}

fn parse_face<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    vertex_count: usize,
    line: usize,
) -> Result<[usize; 3], ObjError> {
    let mut indices = [0; 3];

    for index in &mut indices {
        let field = fields.next().ok_or(ObjError::NonTriangularFace { line })?;

        let vertex_idx = field
            .split_once('/')
            .map_or(field, |(idx, _)| idx)
            .parse::<isize>()
            .map_err(|_| ObjError::InvalidFaceIndex { line })?;

        let resolved = match vertex_idx {
            1.. => Some(vertex_idx as usize - 1),
            ..=-1 => vertex_count.checked_sub(vertex_idx.unsigned_abs()),
            0 => None,
        };

        *index = resolved
            .filter(|value| *value < vertex_count)
            .ok_or(ObjError::InvalidFaceIndex { line })?;
    }

    if fields.next().is_some() {
        return Err(ObjError::NonTriangularFace { line });
    }

    Ok(indices)
}
