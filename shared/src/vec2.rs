use wincode::*;

#[derive(Debug, PartialEq, Clone, Copy)]
#[derive(SchemaWrite, SchemaRead)]
pub struct Vec2{
    pub x: f32,
    pub y: f32
}
impl Vec2{
    pub const fn new(x: f32, y: f32)->Self{Self { x, y }}
    pub const fn x(&self)->&f32{&self.x}
    pub const fn y(&self)->&f32{&self.y}
    pub const fn x_mut(&mut self)->&mut f32{&mut self.x}
    pub const fn y_mut(&mut self)->&mut f32{&mut self.y}
    pub const ZERO: Self = Vec2::new(0.0, 0.0);
    pub const X: Self = Vec2::new(1.0, 0.0);
    pub const Y: Self = Vec2::new(0.0, 1.0);
}




impl std::ops::Add for Vec2{
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}
impl std::ops::AddAssign for Vec2{
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}
impl std::ops::Sub for Vec2{
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}
impl std::ops::SubAssign for Vec2{
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}
impl std::ops::Neg for Vec2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Vec2::new(-self.x, -self.y)
    }
}
impl std::ops::Mul<f32> for Vec2{
    type Output = Vec2;

    fn mul(self, rhs: f32) -> Self::Output {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}
impl std::ops::MulAssign<f32> for Vec2{
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}
impl std::ops::Mul<Vec2> for f32{
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Self::Output {
        Vec2::new(rhs.x * self, rhs.y * self)
    }
}
impl std::ops::Mul for Vec2{
    type Output = f32;

    fn mul(self, rhs: Self) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y
    }
}