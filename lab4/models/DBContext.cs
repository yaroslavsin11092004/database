using Microsoft.EntityFrameworkCore;
using Models;
namespace LabWork {
	public class LabWorkDBContext : DbContext {
		public DbSet<Rooms>? rooms{get;set;}
    protected override void OnConfiguring(DbContextOptionsBuilder optionsBuilder) {
			string connect = "Host=localhost;Port=5432;Username=postgres;Password=123;Database=LabWorkDB";
			optionsBuilder.UseNpgsql(connect);
    }
	}
}
