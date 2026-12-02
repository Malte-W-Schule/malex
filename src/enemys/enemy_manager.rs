
use crate::enemys::enemy::Enemy;
use crate::particles::particle::Particle;
use crate::particles::particle_manager::ParticleManager;

pub struct EnemyManager{
    enemys: Vec<Enemy>,
}

impl EnemyManager{

    pub fn new() -> EnemyManager
    {
        Self{
            enemys: Vec::new(),
        }
    }

    pub fn add_enemy(&mut self, enemy:Enemy){
        self.enemys.push(enemy);
    }

    pub fn draw(&self)
    {
        for enemy in &self.enemys{
            enemy.draw();
        }
    }

    pub fn update(&mut self,particle_manager: &mut ParticleManager)
    {
        for enemy in &mut self.enemys{
            enemy.update(particle_manager);
        }
    }
}