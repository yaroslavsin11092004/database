#include <libpq-fe.h>
#include <string>
#include <exception>
#include <iostream>
#include <cstring>
using namespace std;
class PostgreSQL 
{
	private:
		PGconn* connection;
		string stmtName;
	public:
		PostgreSQL(const string& connectioninfo)
		{
			connection = PQconnectdb(connectioninfo.c_str());
			if (PQstatus(connection) != CONNECTION_OK)
				throw std::runtime_error(PQerrorMessage(connection));
			stmtName = "range_select";
			Oid format[2] = { 701, 701 };
			PGresult* res = PQprepare(connection, stmtName.c_str(), "SELECT * FROM \"Essence\".\"Rooms\" WHERE \"CostPerNight\" <  $1 OR \"CostPerNight\" > $2", 2, format);
			if (PQresultStatus(res) != PGRES_COMMAND_OK)
				throw runtime_error(PQerrorMessage(connection));
			PQclear(res);
		}
		~PostgreSQL()
		{
			PQfinish(connection);
		}
		void selectAll()
		{
			PGresult* res = PQexec(connection, "SELECT * FROM \"Essence\".\"Rooms\"");
			if (PQresultStatus(res) == PGRES_TUPLES_OK)
			{
				for (int i = 0; i < PQntuples(res); i++)
				{
					for (int j = 0; j < PQnfields(res); j++)
						cout << PQfname(res,j) << "::" << PQgetvalue(res, i,j) << " ";
					cout << endl;
				}
			}
			PQclear(res);
		}
		void selectRangeCost(double left, double right)
		{
			char leftBuffer[32], rightBuffer[32];
			snprintf(leftBuffer, sizeof(double), "%.2f", left);
			snprintf(rightBuffer, sizeof(double), "%.2f", right);
			const char* buffer[2] = {leftBuffer, rightBuffer};
			PGresult* res = PQexecPrepared(connection, stmtName.c_str(), 2, buffer, NULL, NULL,0);
			if (PQresultStatus(res) != PGRES_TUPLES_OK) 
				throw runtime_error(PQerrorMessage(connection));
			for (int i = 0; i < PQntuples(res); i++)
			{
				for (int j = 0; j < PQnfields(res); j++)
					cout << PQfname(res,j) << "::" << PQgetvalue(res, i,j) << " ";
				cout << endl;
			}
			PQclear(res);
		}
};
int main()
{	
	try 
	{
		string conn_str = "host=localhost dbname=LabWorkDB user=postgres";
		PostgreSQL db(conn_str);
		db.selectAll();
		cout << "==================================================" << endl;;
		db.selectRangeCost(3000, 9000);
	}
	catch(const exception& e)
	{
		cout << e.what() << endl;
		exit(-1);
	}
	return 0;
}
