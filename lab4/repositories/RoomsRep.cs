using LabWork;
using Models;
using Microsoft.EntityFrameworkCore;
namespace Repositories {
	public class RoomsRep {
		private LabWorkDBContext db_context;
		public RoomsRep(LabWorkDBContext context) {
			db_context = context;
		}
		public async Task<int> create_async(Rooms data) {
			if (db_context != null && db_context.rooms != null) {
				await db_context.rooms.AddAsync(data);
				await db_context.SaveChangesAsync();
				return 0;
			}
			return -1;
		}
		public async Task<List<Rooms>?> read_all_async() {
			if (db_context != null && db_context.rooms != null) {
				return await db_context.rooms.ToListAsync();
			}
			return null;
		}
		public async Task<int> update_async(Rooms value) {
			if (db_context != null && db_context.rooms != null) {
				var data = await db_context.rooms.FindAsync(value.id);
				if (data != null) {
					db_context.Entry(data).CurrentValues.SetValues(value);
					await db_context.SaveChangesAsync();
					return 0;
				}
				else return -1;
			}
			else return -2;
		}
		public async Task<int> delete_async(long id) {
			if (db_context != null && db_context.rooms != null) {
				var data = await db_context.rooms.FindAsync(id);
				if (data != null) {
					db_context.rooms.Remove(data);
					await db_context.SaveChangesAsync();
					return 0;
				}
				else return -1;
			}
			else return -2;
		}
		public async Task<List<Rooms>?> read_another_rooms_async(List<long> roomid) {
			if (db_context != null && db_context.rooms != null) {
				return await db_context.rooms.Where(o => !roomid.Contains(o.id)).ToListAsync();
			}
			else return null;
		}
		public async Task<List<Rooms>?> read_range_cost_rooms_async(double left, double right) {
			if (db_context != null && db_context.rooms != null) {
				return await db_context.rooms.Where(o => o.cost_per_night < left || o.cost_per_night > right).ToListAsync();
			}
			else return null;
		}
	}
}
