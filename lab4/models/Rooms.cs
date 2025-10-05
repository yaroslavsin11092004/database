using System.ComponentModel.DataAnnotations;
using System.ComponentModel.DataAnnotations.Schema;
namespace Models {
	[Table("Rooms", Schema = "Essence")]
	public class Rooms {
		[Column("id")][Key]
		public long id{get;set;}
		[Column("Number")]
		public double number{get;set;}
		[Column("Type")]
		public string? type{get;set;}
		[Column("CostPerNight")]
		public double cost_per_night{get;set;}
		[Column("Capacity")]
		public double capacity{get;set;}
	}
}
