using Repositories;
using Models;
namespace LabWork {
	public class Program {
		static async Task Main() {
			using var context = new LabWorkDBContext();
			var rep = new RoomsRep(context);
			var all_rooms = await rep.read_all_async();	
			if (all_rooms != null) {
				Console.WriteLine("All room in database:");
				foreach(var room in all_rooms) 
					Console.WriteLine($"id:{room.id}||number:{room.number}||type:{room.type}||cost per night:{room.cost_per_night}||capacity:{room.capacity}");
			}
			double left = 5000;
			double right = 8000;
			var range_rooms = await rep.read_range_cost_rooms_async(left, right);
			if (range_rooms != null) {
				Console.WriteLine($"Rooms whose cost per night beyond range ({left}, {right})");
				foreach(var room in range_rooms)
					Console.WriteLine($"id:{room.id}||number:{room.number}||type:{room.type}||cost per night:{room.cost_per_night}||capacity:{room.capacity}");
			}
		}
	}
}
