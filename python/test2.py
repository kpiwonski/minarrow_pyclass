# import pandas as pd

# df = pd.DataFrame({
#     "age": [25, 30, 35, 28, 40],
#     "salary": [50000, 60000, 70000, 58000, 80000],
#     "department": pd.Categorical(["HR", "IT", "IT", "Finance", "HR"]),
#     "experience_level": pd.Categorical(["Junior", "Senior", "Mid", "Mid", "Senior"], categories=["Junior", "Mid", "Senior"], ordered=True),  # ordered categorical
#     "employed": [True, True, False, False, True]
# })

# col_vec = []
# dtypes = []


# for col in df.columns:
#     if isinstance(df[col].dtype, pd.CategoricalDtype):
#         col_vec.append(df[col].cat.codes.to_numpy(copy=False, dtype="int64"))
#     else:    
#         col_vec.append(df[col].to_numpy(copy=False))

#     if isinstance(df[col].dtype, pd.CategoricalDtype) and not df[col].cat.ordered:
#         dtypes.append("category")
#     else:
#         dtypes.append(str(col_vec[-1].dtype))

# import pyarrow as pa

# age = pa.array([25, 30, 35, 28, 40], type=pa.int64())
# salary = pa.array([50000, 60000, 70000, 58000, 80000], type=pa.int64())
# department = pa.array(["HR", "IT", "IT", "Finance", "HR"], type=pa.dictionary(index_type=pa.int32(), value_type=pa.string()))
# experience_level = pa.array(
#     ["Junior", "Senior", "Mid", "Mid", "Senior"],
#     type=pa.dictionary(index_type=pa.int32(), value_type=pa.string())
# )
# employed = pa.array([True, True, False, False, True], type=pa.bool_())

# # Create PyArrow Table
# df = pa.Table.from_arrays(
#     [age, salary, department, experience_level, employed],
#     names=["age", "salary", "department", "experience_level", "employed"]
#     # [experience_level], names=["experience_level"]
# )




import polars as pl

lvl = pl.Enum(["Junior", "Mid", "Senior"])

# Create Polars DataFrame
df = pl.DataFrame({
  "age": [25, 30, 35, 28, 40, 1],
  # "age": [25.23, 30.11, 35.33, 28.14, 40.28],
  "salary": [50000, 60000, 70000, 58000, 80000, 1],
  # "department": pl.Categorical(["HR", "IT", "IT", "Finance", "HR"]),
  # "experience_level": pl.Series(["Junior", "Senior", "Mid", "Mid", "Senior", "Mid"], dtype=lvl),
  "employed": [False,True, True, False, False, True]
})
# # print(df["experience_level"])
import rust_numpy_example
rust_numpy_example.process(df)
# rust_numpy_example.process(df)
# df = rust_numpy_example.process(col_vec, dtypes)
